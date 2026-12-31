//! The words of a song and when each line of them is sung.
//! Parser, search normalization and matching adapted from fursonek/smooth v0.7.1 (GPL-3.0).
use crate::search::encode;
use serde_json::Value;
use std::sync::Arc;

const MAX_LINES: usize = 2000;

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// Seconds from the start.
    pub at: f64,
    /// Empty while nobody sings.
    pub text: String,
}
/// One recording of a song.
#[derive(Clone, Debug, PartialEq)]
pub struct Song {
    pub duration: f64,
    pub lines: Arc<[Line]>,
    pub synced: bool,
}

/// Seconds in `mm:ss`, `mm:ss.xx` or `mm:ss:xx`.
fn time(s: &str) -> Option<f64> {
    let (m, rest) = s.split_once(':')?;
    let m: u32 = m.trim().parse().ok()?;
    let s: f64 = rest.trim().replacen(':', ".", 1).parse().ok()?;
    (s.is_finite() && (0.0..60.0).contains(&s)).then_some(m as f64 * 60.0 + s)
}
/// Lines like `[01:02.50] words`, with several times in front if they are sung again.
pub fn parse(lrc: &str) -> Vec<Line> {
    let (mut out, mut offset) = (vec![], 0.0);
    for l in lrc.lines() {
        let (mut rest, mut times) = (l.trim(), vec![]);
        while let Some((tag, after)) = rest.strip_prefix('[').and_then(|r| r.split_once(']')) {
            if let Some(t) = time(tag) {
                if out.len() + times.len() >= MAX_LINES {
                    return vec![];
                }
                times.push(t);
            } else if let Some(ms) = tag.strip_prefix("offset:").and_then(|o| o.trim().parse::<i32>().ok()) {
                offset = ms as f64 / 1000.0;
            } else {
                break;
            }
            rest = after.trim_start();
        }
        if !times.is_empty() && rest.len() > 4096 {
            return vec![];
        }
        out.extend(times.into_iter().map(|at| Line { at, text: rest.trim().to_string() }));
    }
    // A positive offset means the words come sooner.
    out.iter_mut().for_each(|l| l.at = (l.at - offset).max(0.0));
    out.sort_by(|a, b| a.at.total_cmp(&b.at));
    out
}

/// The title without what shops and video sites add to it.
fn plain(title: &str) -> String {
    const WORDS: [&str; 8] = ["feat", "featuring", "ft", "audio", "áudio", "explicit", "4k", "hd"];
    const BEGINNINGS: [&str; 7] = ["official", "video", "vídeo", "clipe", "lyric", "remaster", "visuali"];
    let extra = |s: &str| s.to_lowercase().split(|c: char| !c.is_alphanumeric()).any(|w| WORDS.contains(&w) || BEGINNINGS.iter().any(|b| w.starts_with(b)));
    let mut t = title.trim().to_string();
    while let Some(open) = t.char_indices().filter(|c| matches!(c.1, '(' | '[')).map(|c| c.0).find(|i| extra(t[*i..].split([')', ']']).next().unwrap_or(""))) {
        let end = t[open..].find([')', ']']).map_or(t.len(), |e| open + e + 1);
        t.replace_range(open..end, "");
    }
    if let Some((song, more)) = t.rsplit_once(" - ") {
        if extra(more) {
            t = song.to_string();
        }
    }
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    if t.is_empty() {
        title.trim().to_string()
    } else {
        t
    }
}
/// Where to ask for a song; `None` for what is hardly one.
pub fn address(title: &str, artist: &str, duration: f64) -> Option<String> {
    let artist = artist.trim().trim_end_matches(" - Topic").trim_end_matches("VEVO").trim();
    if title.trim().is_empty() || artist.is_empty() || title.len() > 512 || artist.len() > 512 || !(1.0..=1200.0).contains(&duration) {
        return None;
    }
    // Video sites put the artist in front, and some channels leave out the spaces of the name. This goes before
    // anything else is cut away: "Video Games" behind it is the song.
    let name = |s: &str| s.split_whitespace().collect::<String>().to_lowercase();
    let (artist, title) = title.split_once(" - ").filter(|(a, _)| name(a) == name(artist)).unwrap_or((artist, title));
    Some(format!("https://lrclib.net/api/search?track_name={}&artist_name={}", encode(&plain(title)), encode(artist.trim())))
}
/// The recordings in an answer that say when each line is sung.
pub fn songs(json: &str) -> Vec<Song> {
    let v: Value = serde_json::from_str(json).unwrap_or_default();
    let song = |x: &Value| {
        let duration = x["duration"].as_f64()?;
        if !duration.is_finite() || duration <= 0.0 || x["instrumental"].as_bool() == Some(true) {
            return None;
        }
        let mut lines = x["syncedLyrics"].as_str().map(parse).unwrap_or_default();
        let synced = lines.iter().any(|l| !l.text.is_empty());
        if !synced {
            lines = x["plainLyrics"].as_str()?.lines().map(|l| Line { at: 0.0, text: l.trim().to_owned() }).collect();
        }
        (!lines.is_empty() && lines.len() <= MAX_LINES && lines.iter().any(|l| !l.text.is_empty())).then_some(Song { duration, lines: lines.into(), synced })
    };
    v.as_array().into_iter().flatten().filter_map(song).collect()
}
/// The recording that is as long as what is playing. In another one the words would come at the wrong time.
pub fn pick(songs: &[Song], duration: f64) -> Option<&Song> {
    let off = |s: &Song| (s.duration - duration).abs();
    songs.iter().filter(|s| duration > 0.0 && off(s) <= 3.0).min_by(|a, b| b.synced.cmp(&a.synced).then_with(|| off(a).total_cmp(&off(b))))
}
/// The line at `t`, unless the first one is still to come.
pub fn line_at(lines: &[Line], t: f64) -> Option<usize> {
    lines.partition_point(|l| l.at <= t).checked_sub(1)
}

/// The requested song is kept only in memory. Exactly one request can be in flight;
/// changing track, opting out or presenting invalidates its answer.
#[derive(Default, Debug)]
pub struct Lookup {
    key: Option<(String, f64)>,
    generation: u64,
    in_flight: Option<u64>,
    attempted: bool,
    pub song: Option<Song>,
}
impl Lookup {
    pub fn sync(&mut self, key: Option<(String, f64)>) -> bool {
        if self.key == key {
            return false;
        }
        self.key = key;
        self.generation = self.generation.wrapping_add(1);
        self.attempted = false;
        self.song = None;
        true
    }
    pub fn ready(&self) -> bool {
        self.key.is_some() && !self.attempted && self.in_flight.is_none()
    }
    pub fn begin(&mut self) -> Option<(u64, String, f64)> {
        if !self.ready() {
            return None;
        }
        let (url, duration) = self.key.clone()?;
        self.in_flight = Some(self.generation);
        self.attempted = true;
        Some((self.generation, url, duration))
    }
    pub fn finish(&mut self, generation: u64, song: Option<Song>) {
        if self.in_flight != Some(generation) {
            return;
        }
        self.in_flight = None;
        if generation == self.generation && self.key.is_some() {
            self.song = song;
        }
    }
    pub fn waiting(&self) -> bool {
        self.key.is_some() && (!self.attempted || self.in_flight == Some(self.generation))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fake_timed_lines_are_sorted_and_follow_seek() {
        let l = parse("[00:12.50] Fake line B\n[00:01.00] Fake line A\n[00:20.00][00:30:25] Fake repeat\n[00:25.00]\n[00:61.00] invalid");
        assert_eq!(l.len(), 5);
        assert_eq!(l[0], Line { at: 1.0, text: "Fake line A".into() });
        assert_eq!([0.0, 12.5, 25.0, 30.25, 1.2].map(|t| line_at(&l, t)), [None, Some(1), Some(3), Some(4), Some(0)]);
    }
    #[test]
    fn old_config_is_opt_in_and_oversized_lrc_is_rejected() {
        let old: crate::config::Home = toml::from_str("media = true").unwrap();
        assert!(!old.lyrics);
        assert!(parse(&format!("{}fake", "[00:01]".repeat(MAX_LINES + 1))).is_empty());
        assert!(parse(&format!("[00:01]{}", "x".repeat(4097))).is_empty());
    }
    #[test]
    fn plain_lyrics_are_available_without_sync() {
        let a = songs(r#"[{"duration":100,"plainLyrics":"Fake morning\nFake sky"},{"duration":100,"instrumental":true,"plainLyrics":"Fake"}]"#);
        assert_eq!(a.len(), 1);
        assert!(!a[0].synced);
        assert_eq!(a[0].lines[1].text, "Fake sky");
    }
    #[test]
    fn rejects_stale_answers_and_does_not_repeat_requests() {
        let mut q = Lookup::default();
        assert!(q.begin().is_none());
        let key = |name: &str| Some((address(name, "Fake artist", 100.0).unwrap(), 100.0));
        q.sync(key("Fake A"));
        let (a, _, _) = q.begin().unwrap();
        assert!(q.begin().is_none());
        q.sync(key("Fake B"));
        assert!(q.begin().is_none());
        let song = Song { duration: 100.0, lines: parse("[00:01] Fake").into(), synced: true };
        q.finish(a, Some(song.clone()));
        assert!(q.song.is_none());
        let (b, _, _) = q.begin().unwrap();
        q.sync(None); // presentation or opt-out
        q.finish(b, Some(song.clone()));
        assert!(q.song.is_none());
        assert!(q.begin().is_none());
        q.sync(key("Fake C"));
        let (c, _, _) = q.begin().unwrap();
        q.finish(c, Some(song));
        assert!(q.song.is_some());
        assert!(!q.waiting() && q.begin().is_none());
    }
    #[test]
    fn reads_lines_in_order() {
        let l = parse("[ar:Somebody]\n[00:12.50] First\n[01:02.00][00:30:25] Again \n[00:20.00]\nno time\n[99] [00:61.0] odd\n[00:01.5");
        let want = [(12.5, "First"), (20.0, ""), (30.25, "Again"), (62.0, "Again")];
        assert_eq!(l, want.map(|(at, text)| Line { at, text: text.into() }));
        assert_eq!(parse("[offset:500]\n[00:02.00]a\n[00:00.10]b").iter().map(|l| l.at).collect::<Vec<_>>(), [0.0, 1.5]);
        assert_eq!([0.0, 12.5, 29.0, 500.0].map(|t| line_at(&l, t)), [None, Some(0), Some(1), Some(3)]);
    }
    #[test]
    fn asks_for_the_song_itself() {
        for (title, want) in [
            ("Song (feat. Other) [Official Video]", "Song"),
            ("Song - 2011 Remaster", "Song"),
            ("Song (Part 2)", "Song (Part 2)"),
            ("Song - Live", "Song - Live"),
            ("Canção (Clipe Oficial", "Canção"),
            ("(Official Video)", "(Official Video)"),
            ("Song (Defeated)", "Song (Defeated)"),
            ("Song (Remastered 2009) [HD]", "Song"),
        ] {
            assert_eq!(plain(title), want);
        }
        assert_eq!(address("Band - A Song (Official Audio)", "Band - Topic", 200.0).unwrap(), "https://lrclib.net/api/search?track_name=A%20Song&artist_name=Band");
        // The words that are cut away can also be a part of the song.
        assert_eq!(address("A Band - Video Games (Official Video)", "A Band", 200.0).unwrap(), "https://lrclib.net/api/search?track_name=Video%20Games&artist_name=A%20Band");
        // Such channels are written without spaces.
        assert_eq!(address("A Band - Song", "ABandVEVO", 200.0).unwrap(), "https://lrclib.net/api/search?track_name=Song&artist_name=A%20Band");
        assert_eq!((address("Talk", "", 200.0), address("Talk", "Channel", 5000.0), address(" ", "x", 200.0)), (None, None, None));
    }
    #[test]
    fn takes_the_recording_of_the_same_length() {
        let s = songs(
            r#"[{"duration":200.0,"syncedLyrics":"[00:01.00]a\n[00:02.00]b"},{"duration":203.4,"syncedLyrics":"[00:03.00]c\n[00:04.00]d"},{"duration":201,"syncedLyrics":null},{"duration":201,"syncedLyrics":""}]"#,
        );
        assert_eq!(s.len(), 2);
        assert_eq!([199.0, 202.9, 210.0, 0.0].map(|d| pick(&s, d).map(|s| s.lines[0].text.as_str())), [Some("a"), Some("c"), None, None]);
        assert!(songs("<html>").is_empty());
    }
}
