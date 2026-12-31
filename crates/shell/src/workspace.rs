//! Capture and restore named work contexts on demand, away from the UI thread.
use crate::app::{file, App};
use crate::jobs::Msg;
use crate::views::topic;
use smooth_core::i18n::tr;
use smooth_core::search::plain;
use smooth_core::workspace::{self as core, Context, Window};
use smooth_core::{rect, Rect};
use smooth_platform::{apps, util, vault, wins};
use std::collections::HashSet;
use std::path::Path;
use std::time::{Duration, Instant};

#[derive(Default)]
pub struct Report {
    done: usize,
    skipped: Vec<String>,
}
impl Report {
    fn text(&self, label: &str) -> String {
        let mut s = format!("{label}: {} · {}: {}", self.done, tr("Skipped windows"), self.skipped.len());
        if !self.skipped.is_empty() {
            let mut names = self.skipped.clone();
            names.sort();
            names.dedup();
            s.push_str(&format!(" · {}", names.join(", ")));
        }
        s
    }
}

pub enum Answer {
    Saved(Vec<Context>, String, Report),
    Deleted(Vec<Context>, String),
    Restored(String, Report, bool),
    Failed(String),
}

fn key(w: &wins::Win) -> String {
    if !w.aumid.is_empty() {
        format!("id:{}", w.aumid)
    } else if !w.exe.is_empty() {
        format!("exe:{}", w.exe)
    } else {
        String::new()
    }
}

fn label(key: &str) -> String {
    if let Some(exe) = key.strip_prefix("exe:") {
        util::file_stem(exe)
    } else {
        key.strip_prefix("id:").filter(|s| !s.is_empty()).unwrap_or(tr("Unknown app")).to_string()
    }
}

fn area(m: &util::Monitor) -> Rect {
    let m = m.within_work_area();
    rect(m.x as f32, m.y as f32, m.w as f32, m.h as f32)
}

fn capture(name: String) -> (Context, Report) {
    let monitors = util::monitors();
    let keys: Vec<_> = monitors.iter().map(|m| util::monitor_identity(m).0).collect();
    let mut windows = Vec::new();
    let mut report = Report::default();
    for w in wins::Lister::default().list() {
        if w.pid == std::process::id() {
            continue;
        }
        let app = key(&w);
        let placement = monitors.iter().position(|m| m.id == w.monitor).and_then(|i| {
            let (position, maximized) = wins::context_position(&w, &monitors[i])?;
            let area = core::relative(position, area(&monitors[i]))?;
            Some(Window { app: app.clone(), title: w.title.clone(), screen: keys[i].clone(), area, maximized })
        });
        if !app.is_empty() && windows.len() < core::MAX_WINDOWS {
            if let Some(p) = placement {
                windows.push(p);
                continue;
            }
        }
        report.skipped.push(label(&app));
    }
    report.done = windows.len();
    (Context { name, windows }, report)
}

/// Only launch an installed app ID or a local executable previously captured, never a command line.
fn launch_target(app: &str, installed: &[apps::App]) -> Option<String> {
    if let Some(id) = app.strip_prefix("id:") {
        return installed.iter().find(|a| a.id.eq_ignore_ascii_case(id)).map(|a| a.id.clone());
    }
    let exe = app.strip_prefix("exe:")?;
    let p = Path::new(exe);
    let local = exe.as_bytes().get(1..3) == Some(b":\\") && exe.as_bytes().first().is_some_and(u8::is_ascii_alphabetic);
    (local && p.is_absolute() && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")) && p.is_file()).then(|| exe.to_string())
}

fn matches(saved: &[Window], live: &[wins::Win]) -> Vec<Option<usize>> {
    let keys: Vec<_> = live.iter().map(key).collect();
    let ids: Vec<_> = keys.iter().zip(live).map(|(k, w)| (k.as_str(), w.title.as_str())).collect();
    core::matching(saved, &ids)
}

fn restore(context: Context, installed: Vec<apps::App>) -> Report {
    let mut report = Report::default();
    let saved = &context.windows[..context.windows.len().min(core::MAX_WINDOWS)];
    let lister = wins::Lister::default();
    let current = lister.list();
    let known: HashSet<_> = current.iter().map(|w| (w.hwnd, w.pid)).collect();
    let mut assigned: Vec<_> = matches(saved, &current).into_iter().map(|i| i.map(|i| current[i].clone())).collect();
    // Missing apps get one launch per saved window, then a single bounded wait for new windows.
    let mut pending = Vec::new();
    for (i, w) in saved.iter().enumerate() {
        if assigned[i].is_none() && core::fit(w.area, rect(0., 0., 100., 100.)).is_some() {
            if let Some(target) = launch_target(&w.app, &installed) {
                pending.push(i);
                util::thread("workspace launch", move || {
                    apps::launch(&target, false);
                });
            }
        }
    }
    let until = Instant::now() + Duration::from_secs(12);
    while !pending.is_empty() {
        let live: Vec<_> = lister.list().into_iter().filter(|w| !known.contains(&(w.hwnd, w.pid)) && !assigned.iter().flatten().any(|a| a.hwnd == w.hwnd)).collect();
        let missing: Vec<_> = pending.iter().map(|&i| saved[i].clone()).collect();
        for (&slot, found) in pending.iter().zip(matches(&missing, &live)) {
            if let Some(i) = found {
                assigned[slot] = Some(live[i].clone());
            }
        }
        pending.retain(|&i| assigned[i].is_none());
        if pending.is_empty() || Instant::now() >= until {
            break;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    // Displays may have changed while an app was opening. Enumerate again just before placement.
    let monitors = util::monitors();
    let ids: Vec<_> = monitors.iter().map(|m| util::monitor_identity(m).0).collect();
    let ids: Vec<_> = ids.iter().map(String::as_str).collect();
    let mut placed = Vec::new();
    for (s, w) in saved.iter().zip(assigned) {
        let target = core::screen_index(&s.screen, &ids).and_then(|i| core::fit(s.area, area(&monitors[i])).map(|r| (monitors[i].id, r)));
        if let (Some(w), Some((monitor, r))) = (w, target) {
            if wins::context_move(&w, monitor, r, s.maximized) {
                placed.push((w, monitor, r, s.maximized, &s.app));
                continue;
            }
        }
        report.skipped.push(label(&s.app));
    }
    // Queued moves can be refused by the application itself. Check them after settling.
    let deadline = Instant::now() + Duration::from_secs(2);
    while !placed.is_empty() {
        placed.retain(|(w, monitor, r, max, _)| {
            if wins::context_placed(w, *monitor, *r, *max) {
                report.done += 1;
                false
            } else {
                true
            }
        });
        if placed.is_empty() || Instant::now() >= deadline {
            break;
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    report.skipped.extend(placed.into_iter().map(|(_, _, _, _, app)| label(app)));
    report.skipped.extend(context.windows.iter().skip(core::MAX_WINDOWS).map(|w| label(&w.app)));
    report
}

fn write(contexts: &[Context]) -> bool {
    serde_json::to_vec(contexts).is_ok_and(|data| vault::write(&file("workspaces.json"), &data).is_ok())
}

impl App {
    fn workspace_ready(&mut self) -> bool {
        if self.run.hands_off {
            return false;
        }
        if self.st.workspace_busy {
            self.say(tr("Workspaces"), tr("Workspace operation in progress"));
            return false;
        }
        self.st.workspace_busy = true;
        self.close(true);
        true
    }

    pub fn save_workspace(&mut self, name: String) {
        if !core::valid_name(&name) {
            return;
        }
        let mut contexts = self.st.workspaces.clone();
        let prior = contexts.iter().position(|c| plain(&c.name) == plain(&name));
        if prior.is_none() && contexts.len() >= core::MAX_CONTEXTS {
            self.say(tr("Workspaces"), tr("Workspace limit reached"));
            return;
        }
        if !self.workspace_ready() {
            return;
        }
        let link = self.link.clone();
        util::thread("workspace save", move || {
            let (context, report) = capture(name.clone());
            let answer = if context.windows.is_empty() {
                Answer::Failed(report.text(tr("Saved windows")))
            } else {
                if let Some(i) = prior {
                    contexts[i] = context;
                } else {
                    contexts.push(context);
                }
                if write(&contexts) {
                    Answer::Saved(contexts, name, report)
                } else {
                    Answer::Failed(tr("Could not save workspace").into())
                }
            };
            link.send(Msg::Workspace(answer));
        });
    }

    pub fn restore_workspace(&mut self, name: String, focus: bool) {
        let Some(c) = self.st.workspaces.iter().find(|c| c.name == name).cloned() else { return };
        if !self.workspace_ready() {
            return;
        }
        let link = self.link.clone();
        let installed = self.st.apps.clone();
        self.say(tr("Workspaces"), tr("Restoring workspace…"));
        util::thread("workspace restore", move || {
            link.send(Msg::Workspace(Answer::Restored(name, restore(c, installed), focus)));
        });
    }

    pub fn delete_workspace(&mut self, name: String) {
        let mut contexts = self.st.workspaces.clone();
        if !contexts.iter().any(|c| c.name == name) || !self.workspace_ready() {
            return;
        }
        contexts.retain(|c| c.name != name);
        let link = self.link.clone();
        util::thread("workspace delete", move || {
            let answer = if write(&contexts) { Answer::Deleted(contexts, name) } else { Answer::Failed(tr("Could not save workspace").into()) };
            link.send(Msg::Workspace(answer));
        });
    }

    pub fn workspace_answer(&mut self, answer: Answer) {
        self.st.workspace_busy = false;
        let (name, body) = match answer {
            Answer::Saved(contexts, name, report) => {
                self.st.workspaces = contexts;
                (name, report.text(tr("Saved windows")))
            }
            Answer::Deleted(contexts, name) => {
                self.st.workspaces = contexts;
                (name, tr("Workspace deleted").into())
            }
            Answer::Restored(name, report, focus) => {
                let mut text = report.text(tr("Restored windows"));
                if focus && report.done > 0 {
                    if self.st.timer.is_none() {
                        self.timer(self.st.cfg.home.focus_minutes * 60, true);
                    } else {
                        text.push_str(&format!(" · {}", tr("Existing timer kept")));
                    }
                }
                (name, text)
            }
            Answer::Failed(body) => (tr("Workspaces").into(), body),
        };
        self.st.workspace_report = Some((name.clone(), body.clone()));
        self.refresh_search();
        self.dirty |= topic::VIEW;
        self.say(&name, &body);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registered_id_only_and_no_command_lines() {
        let apps = vec![apps::App { id: "Calculator!App".into(), name: "Calculator".into(), ..Default::default() }];
        assert_eq!(launch_target("id:calculator!app", &apps).as_deref(), Some("Calculator!App"));
        assert_eq!(launch_target("id:unknown", &apps), None);
        assert_eq!(launch_target("exe:cmd.exe /c calc", &apps), None);
        assert_eq!(launch_target("exe:\\\\server\\tool.exe", &apps), None);
        assert_eq!(launch_target("exe:C:\\tool.txt", &apps), None);
    }
}
