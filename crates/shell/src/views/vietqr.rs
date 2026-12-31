//! The pill's local transfer request. Never expose a recipient in the window title.
use crate::state::{Act, Field, State};
use crate::ui::*;
use crate::vietqr::Command;
use smooth_core::i18n::tr;
use smooth_core::qr::vietqr::{bank, BANKS};
use smooth_core::Rect;

pub fn size(ctx: Ctx) -> (f32, f32) {
    (416.0_f32.min(ctx.w - 24.0), 476.0_f32.min(ctx.h - 24.0))
}

fn suggestions(ui: &mut Ui, mut a: Rect) {
    let query = ui.st.draft(Field::Bank).trim();
    if let Some((_, bin, name)) = bank(query) {
        ui.text(&format!("{name}  ·  {bin}"), a, 13.0, 500, ui.c.text);
        return;
    }
    let prefix = |s: &str| s.get(..query.len()).is_some_and(|p| p.eq_ignore_ascii_case(query));
    let w = (a.w + 6.0) / 3.0;
    for &(code, bin, name) in BANKS.iter().filter(|(c, b, n)| prefix(c) || prefix(b) || prefix(n)).take(3) {
        let label = if ui.p.measure(name, 13.0, 600) < w - 24.0 { name } else { code };
        ui.button(a.cut_left(w - 6.0), None, label, Kind::Normal, Act::VietQr(Command::Choose(name))).detail = bin.into();
        a.cut_left(6.0);
    }
}

fn field(ui: &mut Ui, mut a: Rect, f: Field, label: &str, hint: &str) {
    ui.text(label, a.cut_top(23.0), 13.0, 500, ui.c.text);
    let spot = ui.out.spots.len();
    ui.field(a, f, hint, None, 14.0);
    ui.out.spots[spot].label = label.into();
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(20.0, 16.0);
    if st.cfg.context.presentation {
        ui.center(tr("Presentation mode"), a, 14.0, 500, c.text);
        return;
    }
    let mut head = a.cut_top(34.0);
    ui.p.icon(g::QR, head.cut_left(26.0), 20.0, c.text);
    head.cut_left(8.0);
    ui.icon_button(head.cut_right(34.0), g::CLOSE, tr("Close"), Act::Close);
    ui.text(tr("Receive with VietQR"), head, 18.0, 600, c.text);
    let mut foot = a.cut_bottom(38.0);
    a.cut_top(6.0);
    if let Some(code) = &st.vietqr.code {
        receipt(ui, st, a, code);
        ui.button(foot.cut_left(foot.w * 0.42), Some(g::EDIT), tr("Edit"), Kind::Normal, Act::VietQr(Command::Edit));
        foot.cut_left(10.0);
        ui.button(foot, None, tr("Close"), Kind::Primary, Act::Close);
        return;
    }
    let help = a.cut_bottom(42.0);
    let row = ((a.h - 36.0) / 4.0).min(70.0);
    field(ui, a.cut_top(row - 6.0), Field::Bank, tr("Bank"), tr("Name, code or BIN"));
    a.cut_top(5.0);
    suggestions(ui, a.cut_top(31.0));
    a.cut_top(6.0);
    for (f, label, hint) in [
        (Field::Account, tr("Account number"), tr("Digits only")),
        (Field::Amount, tr("Amount in VND (optional)"), tr("Let the sender enter it")),
        (Field::TransferNote, tr("Transfer note (optional)"), tr("Up to 25 characters without accents")),
    ] {
        field(ui, a.cut_top(row - 6.0), f, label, hint);
        a.cut_top(6.0);
    }
    if let Some(msg) = st.vietqr.error {
        ui.para(msg, help, 13.0, c.bad);
    } else {
        ui.para(tr("Creating a code saves the bank and account encrypted on this PC."), help, 12.5, c.dim);
    }
    if st.vietqr.saved {
        ui.button(foot.cut_left(foot.w * 0.46), None, tr("Forget account"), Kind::Normal, Act::VietQr(Command::Forget));
        foot.cut_left(10.0);
    }
    ui.button(foot, Some(g::QR), tr("Create VietQR"), Kind::Primary, Act::VietQr(Command::Generate));
}

fn receipt(ui: &Ui, st: &State, mut a: Rect, code: &smooth_core::qr::Code) {
    let Some((_, _, name)) = bank(st.draft(Field::Bank)) else { return };
    let account = st.draft(Field::Account).trim();
    ui.center(&format!("{name}  ·  {account}"), a.cut_top(25.0), 15.0, 600, ui.c.text);
    let note = st.draft(Field::TransferNote).trim();
    if !note.is_empty() {
        ui.center(note, a.cut_bottom(32.0), 14.0, 400, ui.c.text);
    }
    let amount = st.draft(Field::Amount).trim().trim_start_matches('0');
    if !amount.is_empty() {
        // Group digits on screen only. The payment payload always contains whole VND.
        let mut label = amount.to_owned();
        for i in (1..amount.len()).rev().skip(2).step_by(3) {
            label.insert(i, ' ');
        }
        ui.center(&format!("{label} VND"), a.cut_bottom(28.0), 19.0, 600, ui.c.text);
    }
    let size = a.w.min(a.h - 8.0);
    super::clips::squares(ui, code, a.center(size, size));
}
