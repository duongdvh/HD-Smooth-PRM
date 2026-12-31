pub const CTRL: u8 = 1;
pub const ALT: u8 = 2;
pub const WIN: u8 = 4;
pub const SHIFT: u8 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shortcut(u32);
impl Shortcut {
    /// Windows virtual-key numbers; exclude text/IME keys and layout-dependent OEM punctuation.
    pub fn capture(key: u16, mods: u8, altgr: bool, repeat: bool, injected: bool) -> Option<Self> {
        if altgr
            || repeat
            || injected
            || mods & (CTRL | ALT | WIN) == 0
            || mods & !(CTRL | ALT | WIN | SHIFT) != 0
            || !matches!(key, 0x30..=0x39 | 0x41..=0x5A | 0x60..=0x69 | 0x70..=0x87 | 0x08 | 0x09 | 0x0D | 0x1B | 0x20..=0x28 | 0x2C..=0x2E)
        {
            return None;
        }
        Some(Self(u32::from(key) | (u32::from(mods) << 16)))
    }
    pub fn packed(self) -> u32 {
        self.0
    }
    pub fn unpack(packed: u32) -> Option<Self> {
        if packed >> 24 != 0 {
            return None;
        }
        Self::capture(packed as u16, (packed >> 16) as u8, false, false, false)
    }
    /// Only the UI thread formats a chord. Names are standard keyboard legends.
    pub fn label(self) -> String {
        let mut label = String::new();
        let mods = (self.0 >> 16) as u8;
        for (bit, name) in [(CTRL, "Ctrl"), (ALT, "Alt"), (WIN, "Win"), (SHIFT, "Shift")] {
            if mods & bit != 0 {
                label.push_str(name);
                label.push_str(" + ");
            }
        }
        let key = self.0 as u16;
        let name = match key {
            0x30..=0x39 | 0x41..=0x5A => char::from_u32(u32::from(key)).unwrap().to_string(),
            0x60..=0x69 => format!("Num {}", key - 0x60),
            0x70..=0x87 => format!("F{}", key - 0x6F),
            0x08 => "Backspace".into(),
            0x09 => "Tab".into(),
            0x0D => "Enter".into(),
            0x1B => "Esc".into(),
            0x20 => "Space".into(),
            0x21 => "PgUp".into(),
            0x22 => "PgDn".into(),
            0x23 => "End".into(),
            0x24 => "Home".into(),
            0x25 => "←".into(),
            0x26 => "↑".into(),
            0x27 => "→".into(),
            0x28 => "↓".into(),
            0x2C => "PrtSc".into(),
            0x2D => "Ins".into(),
            0x2E => "Del".into(),
            _ => unreachable!("validated virtual key"),
        };
        label.push_str(&name);
        label
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn eligible_shortcuts_round_trip() {
        for (key, mods, name) in [(0x43, CTRL, "Ctrl + C"), (0x09, ALT, "Alt + Tab"), (0x53, WIN | SHIFT, "Win + Shift + S"), (0x7B, CTRL | ALT, "Ctrl + Alt + F12")] {
            let chord = Shortcut::capture(key, mods, false, false, false).unwrap();
            assert_eq!(Shortcut::unpack(chord.packed()).unwrap().label(), name);
        }
    }
    #[test]
    fn private_or_non_shortcut_keys_are_never_retained() {
        for (key, mods, altgr, repeat, injected) in [
            (0x41, 0, false, false, false),
            (0x41, SHIFT, false, false, false),
            (0x41, CTRL | ALT, true, false, false),
            (0x41, CTRL, false, true, false),
            (0x41, CTRL, false, false, true),
            (0xA2, WIN, false, false, false),
            (0xE7, CTRL, false, false, false),
            (0xBA, CTRL, false, false, false),
        ] {
            assert!(Shortcut::capture(key, mods, altgr, repeat, injected).is_none());
        }
        assert!(Shortcut::unpack(0).is_none());
    }
}
