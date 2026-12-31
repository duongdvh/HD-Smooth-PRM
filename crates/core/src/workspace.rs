//! Work contexts are saved relative to a monitor's work area, not to a transient handle.
use crate::{rect, Rect};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Context {
    pub name: String,
    pub windows: Vec<Window>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Window {
    pub app: String,
    pub title: String,
    pub screen: String,
    pub area: [f32; 4],
    pub maximized: bool,
}

pub const MAX_WINDOWS: usize = 64;
pub const MAX_CONTEXTS: usize = 24;

fn valid(r: Rect) -> bool {
    [r.x, r.y, r.w, r.h].into_iter().all(f32::is_finite) && r.w >= 1. && r.h >= 1.
}

pub fn relative(window: Rect, work: Rect) -> Option<[f32; 4]> {
    if !valid(window) || !valid(work) {
        return None;
    }
    Some([(window.x - work.x) / work.w, (window.y - work.y) / work.h, window.w / work.w, window.h / work.h])
}

pub fn fit(area: [f32; 4], work: Rect) -> Option<Rect> {
    let [x, y, w, h] = area;
    if !valid(work) || !area.into_iter().all(f32::is_finite) || w <= 0. || h <= 0. {
        return None;
    }
    let w = (work.w * w).clamp(1., work.w);
    let h = (work.h * h).clamp(1., work.h);
    Some(rect((work.x + (work.w * x).clamp(0., work.w - w)).round(), (work.y + (work.h * y).clamp(0., work.h - h)).round(), w.round(), h.round()))
}

/// Exact window titles first, then other windows of the same app, without reusing one.
pub fn matching(saved: &[Window], live: &[(&str, &str)]) -> Vec<Option<usize>> {
    let mut used = vec![false; live.len()];
    let mut matched = vec![None; saved.len()];
    for exact in [true, false] {
        for (w, slot) in saved.iter().zip(&mut matched) {
            if slot.is_some() || w.app.is_empty() {
                continue;
            }
            if let Some(i) = live.iter().enumerate().position(|(i, (app, title))| !used[i] && w.app.eq_ignore_ascii_case(app) && (!exact || w.title == *title)) {
                used[i] = true;
                *slot = Some(i);
            }
        }
    }
    matched
}

pub fn screen_index(saved: &str, screens: &[&str]) -> Option<usize> {
    screens.iter().position(|s| *s == saved).or_else(|| (!screens.is_empty()).then_some(0))
}

pub fn valid_name(name: &str) -> bool {
    !name.trim().is_empty() && name.chars().count() <= 64 && !name.chars().any(char::is_control)
}

/// Match each word of a localized command, keeping the spelling of the name.
pub fn save_name(query: &str, prefix: &str) -> Option<String> {
    let mut words = query.split_whitespace();
    for expected in prefix.split_whitespace() {
        if crate::search::plain(words.next()?) != crate::search::plain(expected) {
            return None;
        }
    }
    let name = words.collect::<Vec<_>>().join(" ");
    valid_name(&name).then_some(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn saved(app: &str, title: &str) -> Window {
        Window { app: app.into(), title: title.into(), screen: "display".into(), area: [0., 0., 0.5, 1.], maximized: false }
    }

    #[test]
    fn positions_follow_work_area_and_clamp_offscreen() {
        let old = rect(-1920., 40., 1920., 1040.);
        let new = rect(0., 0., 1280., 720.);
        let area = relative(rect(-960., 40., 960., 520.), old).unwrap();
        assert_eq!(fit(area, new), Some(rect(640., 0., 640., 360.)));
        assert_eq!(fit([-0.5, 0.8, 1.5, 0.5], new), Some(rect(0., 360., 1280., 360.)));
        assert!(fit([f32::NAN, 0., 1., 1.], new).is_none());
        assert!(fit([0., 0., -1., 1.], new).is_none());
        assert!(relative(rect(0., 0., 0., 1.), old).is_none());
    }

    #[test]
    fn exact_titles_have_priority_and_each_window_is_used_once() {
        let saved = [saved("editor", "old"), saved("EDITOR", "B"), saved("browser", "A"), saved("editor", "extra")];
        let live = [("editor", "B"), ("editor", "new"), ("terminal", "A")];
        assert_eq!(matching(&saved, &live), [Some(1), Some(0), None, None]);
    }

    #[test]
    fn missing_monitor_uses_primary_and_commands_keep_original_spelling() {
        assert_eq!(screen_index("secondary", &["primary", "secondary"]), Some(1));
        assert_eq!(screen_index("missing", &["primary", "secondary"]), Some(0));
        assert_eq!(screen_index("missing", &[]), None);
        assert_eq!(save_name("LUU BOI CANH Học tập", "Lưu bối cảnh"), Some("Học tập".into()));
        assert_eq!(save_name("save workspace", "save workspace"), None);
        assert_eq!(save_name("save workspaces School", "save workspace"), None);
        assert!(!valid_name(&"x".repeat(65)));
    }

    #[test]
    fn saved_names_and_geometry_round_trip() {
        let c = Context { name: "Học tập".into(), windows: vec![saved("editor", "B")] };
        assert_eq!(serde_json::from_str::<Context>(&serde_json::to_string(&c).unwrap()).unwrap(), c);
    }
}
