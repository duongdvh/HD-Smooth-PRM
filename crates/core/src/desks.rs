//! Desktop count and current position, derived from Explorer's ordered GUIDs.
//! Based on fursonek/smooth v0.7.1 (GPL-3.0), platform/desks.rs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Desks {
    count: usize,
    shown: usize,
}

impl Desks {
    pub fn read(ids: &[u8], current: &[u8]) -> Option<Self> {
        let (ids, tail) = ids.as_chunks::<16>();
        if ids.is_empty() || ids.len() > 256 || !tail.is_empty() || ids.iter().enumerate().any(|(n, id)| ids[..n].contains(id)) {
            return None;
        }
        let shown = if ids.len() == 1 && current.is_empty() { 0 } else { ids.iter().position(|id| id == current)? };
        Some(Self { count: ids.len(), shown })
    }

    pub fn count(self) -> usize {
        self.count
    }

    pub fn number(self) -> usize {
        self.shown + 1
    }

    /// Whether an adjacent switch is possible and whether it goes right.
    pub fn step(self, by: i32) -> Option<bool> {
        match by.cmp(&0) {
            std::cmp::Ordering::Less if self.shown > 0 => Some(false),
            std::cmp::Ordering::Greater if self.shown + 1 < self.count => Some(true),
            _ => None,
        }
    }
}

/// One adjacent switch per wheel event, accumulating high-resolution deltas.
pub fn wheel(remainder: &mut i32, delta: i32) -> i32 {
    let total = remainder.saturating_add(delta);
    *remainder = total % 120;
    -(total / 120).signum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_wheel_steps_and_no_overshoot() {
        let mut remainder = 0;
        assert_eq!(wheel(&mut remainder, 60), 0);
        assert_eq!(wheel(&mut remainder, 60), -1);
        assert_eq!(wheel(&mut remainder, -360), 1);
        assert_eq!(remainder, 0);
    }

    #[test]
    fn registry_order_and_boundaries() {
        let ids = [[1; 16], [2; 16], [3; 16]].concat();
        let d = Desks::read(&ids, &[2; 16]).unwrap();
        assert_eq!((d.count, d.shown), (3, 1));
        assert_eq!((d.step(-1), d.step(1), d.step(0)), (Some(false), Some(true), None));
        let first = Desks::read(&ids, &[1; 16]).unwrap();
        assert_eq!(first.step(-1), None);
        let last = Desks::read(&ids, &[3; 16]).unwrap();
        assert_eq!(last.step(1), None);
    }

    #[test]
    fn incomplete_or_unknown_data_is_not_a_desktop() {
        assert!(Desks::read(&[], &[]).is_none());
        assert!(Desks::read(&[1; 17], &[1; 16]).is_none());
        assert!(Desks::read(&[[1; 16], [2; 16]].concat(), &[3; 16]).is_none());
        assert!(Desks::read(&[[1; 16], [1; 16]].concat(), &[1; 16]).is_none());
        assert!(Desks::read(&[1; 16], &[2; 16]).is_none());
        let single = Desks::read(&[1; 16], &[]).unwrap();
        assert_eq!((single.step(-1), single.step(1)), (None, None));
    }
}
