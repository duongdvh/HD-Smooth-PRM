//! A recipient is decrypted only while its panel is in use.
use crate::app::{file, App};
use crate::state::{Field, State, What};
use crate::views::topic;
use smooth_core::edit::TextBox;
use smooth_core::i18n::tr;
use smooth_core::qr::{
    self,
    vietqr::{bank, payload, Error},
};
use smooth_platform::vault;
use std::io::{self, ErrorKind};
use std::path::Path;

const FILE: &str = "vietqr.dat";

#[derive(Default)]
pub struct Panel {
    pub code: Option<qr::Code>,
    pub error: Option<&'static str>,
    pub saved: bool,
}

#[derive(Clone, Copy)]
pub enum Command {
    Choose(&'static str),
    Generate,
    Edit,
    Forget,
}

impl State {
    pub fn clear_vietqr(&mut self) {
        self.vietqr = Panel::default();
        for field in [Field::Bank, Field::Account, Field::Amount, Field::TransferNote] {
            self.drafts.remove(&field);
        }
    }

    fn load_recipient(&mut self, path: &Path) -> io::Result<()> {
        let bytes = vault::read_sealed(path)?;
        let (bin, account): (String, String) = serde_json::from_slice(&bytes)?;
        let (_, expected, name) = bank(&bin).ok_or(ErrorKind::InvalidData)?;
        if bin != expected {
            return Err(ErrorKind::InvalidData.into());
        }
        payload(&bin, &account, "", "").map_err(|_| ErrorKind::InvalidData)?;
        self.drafts.insert(Field::Bank, TextBox::new(name));
        self.drafts.insert(Field::Account, TextBox::new(&account));
        self.vietqr.saved = true;
        Ok(())
    }

    pub fn generate_vietqr(&mut self, save_to: Option<&Path>) -> Result<(), &'static str> {
        self.vietqr.code = None;
        if self.cfg.context.presentation {
            return Err(tr("Presentation mode"));
        }
        let id = self.draft(Field::Bank);
        let account = self.draft(Field::Account).trim();
        let data = payload(id, account, self.draft(Field::Amount), self.draft(Field::TransferNote)).map_err(|e| match e {
            Error::Bank => tr("Choose a bank by name, code or BIN."),
            Error::Account => tr("Enter up to 19 account digits."),
            Error::Amount => tr("Use a positive whole amount, up to 13 digits."),
            Error::Note => tr("Use up to 25 characters without accents."),
        })?;
        let code = qr::code(&data).ok_or(tr("Could not create VietQR"))?;
        if let Some(path) = save_to {
            let (_, bin, _) = bank(id).ok_or(tr("Choose a bank by name, code or BIN."))?;
            let bytes = serde_json::to_vec(&(bin, account)).map_err(|_| tr("Could not save the encrypted account."))?;
            vault::write(path, &bytes).map_err(|_| tr("Could not save the encrypted account."))?;
            self.vietqr.saved = true;
        }
        self.vietqr.code = Some(code);
        Ok(())
    }
}

impl App {
    pub fn open_vietqr(&mut self) {
        self.st.clear_vietqr();
        if self.st.cfg.context.presentation || self.run.hands_off {
            return;
        }
        if let Err(e) = self.st.load_recipient(&file(FILE)) {
            if e.kind() != ErrorKind::NotFound {
                self.st.vietqr.error = Some(tr("Could not read the saved account."));
                self.st.vietqr.saved = true;
            }
        }
        self.set_field(Some(if self.st.draft(Field::Account).is_empty() { Field::Bank } else { Field::Amount }));
    }

    pub fn vietqr(&mut self, command: Command) {
        if self.panel() != Some(&What::VietQr) || self.st.cfg.context.presentation || self.run.hands_off {
            return;
        }
        self.show_focus(None);
        self.set_field(None);
        self.st.vietqr.error = None;
        match command {
            Command::Choose(name) => {
                self.st.vietqr.code = None;
                self.st.drafts.insert(Field::Bank, TextBox::new(name));
                self.set_field(Some(Field::Account));
            }
            Command::Generate => self.st.vietqr.error = self.st.generate_vietqr(Some(&file(FILE))).err(),
            Command::Edit => {
                self.st.vietqr.code = None;
                self.set_field(Some(Field::Amount));
            }
            Command::Forget => match std::fs::remove_file(file(FILE)) {
                Err(e) if e.kind() != ErrorKind::NotFound => self.st.vietqr.error = Some(tr("Could not remove the saved account.")),
                _ => {
                    self.st.clear_vietqr();
                    self.set_field(Some(Field::Bank));
                }
            },
        }
        self.dirty |= topic::VIEW;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> State {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: smooth_core::config::Lang::En, accent: None };
        let mut st = State::new(Default::default(), look);
        for (field, value) in [(Field::Bank, "VCB"), (Field::Account, "0001234567"), (Field::Amount, "150000"), (Field::TransferNote, "TEST QR 02")] {
            st.drafts.insert(field, TextBox::new(value));
        }
        st
    }

    #[test]
    fn only_the_encrypted_recipient_survives_closing() {
        let path = std::env::temp_dir().join(format!("smooth-qr-{}.dat", std::process::id()));
        let mut st = sample();
        st.generate_vietqr(Some(&path)).unwrap();
        assert!(st.vietqr.code.is_some());
        let bytes = std::fs::read(&path).unwrap();
        assert!(!bytes.windows(10).any(|s| s == b"0001234567"));
        let plain = vault::read_sealed(&path).unwrap();
        assert_eq!(plain, br#"["970436","0001234567"]"#);
        st.clear_vietqr();
        assert!(st.vietqr.code.is_none() && st.draft(Field::Account).is_empty());
        st.load_recipient(&path).unwrap();
        assert_eq!(st.draft(Field::Bank), "Vietcombank");
        assert_eq!(st.draft(Field::Account), "0001234567");
        assert!(st.draft(Field::Amount).is_empty() && st.draft(Field::TransferNote).is_empty());
        st.drafts.insert(Field::Account, TextBox::new("invalid"));
        assert!(st.generate_vietqr(Some(&path)).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        std::fs::write(&path, plain).unwrap();
        st.clear_vietqr();
        assert!(st.load_recipient(&path).is_err());
        assert!(st.draft(Field::Account).is_empty());
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn presentation_and_storage_failures_leave_no_code() {
        let mut st = sample();
        st.generate_vietqr(None).unwrap();
        st.cfg.context.presentation = true;
        assert!(st.generate_vietqr(None).is_err());
        assert!(st.vietqr.code.is_none());
        st.cfg.context.presentation = false;
        assert!(st.generate_vietqr(Some(Path::new(""))).is_err());
        assert!(st.vietqr.code.is_none());
    }
}
