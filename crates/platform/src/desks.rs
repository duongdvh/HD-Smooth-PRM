//! Read-only desktop tracking, adapted from fursonek/smooth v0.7.1 (GPL-3.0).
//! Explorer's values are not a documented API. No private COM or process injection.
use crate::{util, Post};
use smooth_core::desks::Desks;
use std::sync::Arc;
use windows::core::HSTRING;
use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_EVENT, WAIT_OBJECT_0};
use windows::Win32::System::Registry::*;
use windows::Win32::System::Threading::{CreateEventW, SetEvent, WaitForMultipleObjects, INFINITE};

const EXPLORER: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer";
const PLACE: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops";

fn read() -> Option<Desks> {
    let ids = util::reg_bytes(HKEY_CURRENT_USER, PLACE, "VirtualDesktopIDs")?;
    let shown = util::reg_bytes(HKEY_CURRENT_USER, PLACE, "CurrentVirtualDesktop").unwrap_or_default();
    Desks::read(&ids, &shown)
}

struct Event(HANDLE);
// The event is shared only to signal termination; its handle outlives the waiter.
unsafe impl Send for Event {}
unsafe impl Sync for Event {}
impl Event {
    fn new() -> Option<Self> {
        unsafe { CreateEventW(None, false, false, None) }.ok().map(Self)
    }
}
impl Drop for Event {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}
pub struct Watch(Arc<Event>);
impl Drop for Watch {
    fn drop(&mut self) {
        unsafe {
            let _ = SetEvent(self.0 .0);
        }
    }
}

/// Watch only while needed. If Explorer hasn't made the key yet, wait for its creation.
pub fn watch(post: Post<Option<Desks>>) -> Option<Watch> {
    let stop = Arc::new(Event::new()?);
    let watch = Watch(stop.clone());
    util::thread("desks", move || unsafe {
        let Some(changed) = Event::new() else {
            post(None);
            return;
        };
        let mut last = None;
        loop {
            let mut key = HKEY::default();
            let exact = RegOpenKeyExW(HKEY_CURRENT_USER, &HSTRING::from(PLACE), None, KEY_NOTIFY, &mut key).is_ok();
            if !exact && RegOpenKeyExW(HKEY_CURRENT_USER, &HSTRING::from(EXPLORER), None, KEY_NOTIFY, &mut key).is_err() {
                post(None);
                break;
            }
            // Arm before reading so a concurrent change cannot be lost.
            let armed = RegNotifyChangeKeyValue(key, !exact, REG_NOTIFY_CHANGE_NAME | REG_NOTIFY_CHANGE_LAST_SET, Some(changed.0), true).is_ok();
            let current = read();
            if last != Some(current) {
                last = Some(current);
                post(current);
            }
            let again = armed && WaitForMultipleObjects(&[stop.0, changed.0], false, INFINITE) == WAIT_EVENT(WAIT_OBJECT_0.0 + 1);
            let _ = RegCloseKey(key);
            if !again {
                if !armed {
                    post(None);
                }
                break;
            }
        }
    });
    Some(watch)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn watch_reports_and_stops_without_writing_registry() {
        let (tx, rx) = std::sync::mpsc::channel();
        let watch = watch(Arc::new(move |d| {
            let _ = tx.send(d);
        }))
        .unwrap();
        let _ = rx.recv_timeout(Duration::from_secs(5)).unwrap();
        drop(watch);
        loop {
            match rx.recv_timeout(Duration::from_secs(5)) {
                Ok(_) => continue,
                Err(e) => {
                    assert_eq!(e, std::sync::mpsc::RecvTimeoutError::Disconnected);
                    break;
                }
            }
        }
    }
}
