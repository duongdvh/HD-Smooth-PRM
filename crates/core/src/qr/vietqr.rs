//! NAPAS QR IBFT to account (technical specification v1.5.2, §§5.2, 6.3).
//! The QR payload is for display only. Never log or persist it.

// Short code, BIN, display name. Offline subset of https://api.vietqr.io/v2/banks.
// Prefix matches are suggestions only. Never guess a destination.
pub const BANKS: &[(&str, &str, &str)] = &[
    ("ICB", "970415", "VietinBank"),
    ("VCB", "970436", "Vietcombank"),
    ("BIDV", "970418", "BIDV"),
    ("VBA", "970405", "Agribank"),
    ("OCB", "970448", "OCB"),
    ("MB", "970422", "MBBank"),
    ("TCB", "970407", "Techcombank"),
    ("ACB", "970416", "ACB"),
    ("VPB", "970432", "VPBank"),
    ("TPB", "970423", "TPBank"),
    ("STB", "970403", "Sacombank"),
    ("HDB", "970437", "HDBank"),
    ("VCCB", "970454", "VietCapitalBank"),
    ("SCB", "970429", "SCB"),
    ("VIB", "970441", "VIB"),
    ("SHB", "970443", "SHB"),
    ("EIB", "970431", "Eximbank"),
    ("MSB", "970426", "MSB"),
    ("CAKE", "546034", "CAKE"),
    ("Ubank", "546035", "Ubank"),
    ("TIMO", "963388", "Timo"),
    ("SGICB", "970400", "SaigonBank"),
    ("BAB", "970409", "BacABank"),
    ("PVCB", "970412", "PVcomBank"),
    ("MBV", "970414", "MBV"),
    ("NCB", "970419", "NCB"),
    ("SHBVN", "970424", "ShinhanBank"),
    ("ABB", "970425", "ABBANK"),
    ("VAB", "970427", "VietABank"),
    ("NAB", "970428", "NamABank"),
    ("PGB", "970430", "PGBank"),
    ("VIETBANK", "970433", "VietBank"),
    ("BVB", "970438", "BaoVietBank"),
    ("SEAB", "970440", "SeABank"),
    ("COOPBANK", "970446", "COOPBANK"),
    ("LPB", "970449", "LPBank"),
    ("KLB", "970452", "KienLongBank"),
    ("KBank", "668888", "KBank"),
    ("IVB", "970434", "IndovinaBank"),
    ("CBB", "970444", "CBBank"),
    ("CIMB", "422589", "CIMB"),
    ("WVN", "970457", "Woori"),
    ("KBHN", "970462", "KookminHN"),
    ("KBHCM", "970463", "KookminHCM"),
];

pub fn bank(input: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let input = input.trim();
    BANKS.iter().copied().find(|(code, bin, name)| input == *bin || input.eq_ignore_ascii_case(code) || input.eq_ignore_ascii_case(name))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Error {
    Bank,
    Account,
    Amount,
    Note,
}

fn digits(s: &str, max: usize) -> bool {
    s.len() <= max && s.bytes().all(|b| b.is_ascii_digit()) && s.bytes().any(|b| b != b'0')
}

// CRC-16/CCITT-FALSE over the complete ASCII payload including the final tag and length.
fn crc(bytes: &[u8]) -> u16 {
    let mut crc = 0xffffu16;
    for &byte in bytes {
        crc ^= (byte as u16) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 { (crc << 1) ^ 0x1021 } else { crc << 1 };
        }
    }
    crc
}

fn tag(id: &str, value: &str) -> String {
    format!("{id}{:02}{value}", value.len())
}

pub fn payload(bank_id: &str, account: &str, amount: &str, note: &str) -> Result<String, Error> {
    let (_, bin, _) = bank(bank_id).ok_or(Error::Bank)?;
    let (account, amount, note) = (account.trim(), amount.trim(), note.trim());
    if !digits(account, 19) {
        return Err(Error::Account);
    }
    if !amount.is_empty() && !digits(amount, 13) {
        return Err(Error::Amount);
    }
    if note.len() > 25 || note == "***" || !note.bytes().all(|b| (b' '..=b'~').contains(&b)) {
        return Err(Error::Note);
    }

    let recipient = format!("0006{bin}{}", tag("01", account));
    let napas = format!("0010A000000727{}0208QRIBFTTA", tag("01", &recipient));
    let method = if amount.is_empty() && note.is_empty() { "11" } else { "12" };
    let mut s = format!("0002010102{method}{}5303704", tag("38", &napas));
    if !amount.is_empty() {
        s.push_str(&tag("54", amount.trim_start_matches('0')));
    }
    s.push_str("5802VN");
    if !note.is_empty() {
        s.push_str(&tag("62", &tag("08", note)));
    }
    s.push_str("6304");
    Ok(format!("{s}{:04X}", crc(s.as_bytes())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_and_complete_payloads_for_a_fictitious_account() {
        assert_eq!(crc(b"123456789"), 0x29B1);
        for (amount, note, expected) in [
            ("", "", "00020101021138540010A00000072701240006970436011000012345670208QRIBFTTA53037045802VN6304FC6F"),
            ("150000", "TEST QR 02", "00020101021238540010A00000072701240006970436011000012345670208QRIBFTTA530370454061500005802VN62140810TEST QR 026304DE15"),
            ("", "TEST QR 02", "00020101021238540010A00000072701240006970436011000012345670208QRIBFTTA53037045802VN62140810TEST QR 026304BDF8"),
            ("150000", "", "00020101021238540010A00000072701240006970436011000012345670208QRIBFTTA530370454061500005802VN630454C2"),
        ] {
            assert_eq!(payload("vcb", "0001234567", amount, note).unwrap(), expected);
        }
    }

    #[test]
    fn each_bank_round_trips_by_code_bin_and_name() {
        for &row in BANKS {
            for key in [row.0, row.1, row.2] {
                assert_eq!(bank(key), Some(row));
            }
            assert!(digits(row.1, 6) && row.1.len() == 6);
        }
    }

    #[test]
    fn rejects_unknown_recipients_and_never_truncates_or_rounds() {
        use Error::*;
        for name in ["", "Viet", "000000", "VCBB"] {
            assert_eq!(payload(name, "0001234567", "", ""), Err(Bank));
        }
        for number in ["", "00000000", "12 34", "+123", "１２３", "01234567890123456789"] {
            assert_eq!(payload("VCB", number, "", ""), Err(Account));
        }
        for v in ["0", "-5", "1.50", "1,000", "1e6", "10000000000000"] {
            assert_eq!(payload("VCB", "0001234567", v, ""), Err(Amount));
        }
        for note in ["***", "Tiền", "line\nbreak", "abcdefghijklmnopqrstuvwxyz"] {
            assert_eq!(payload("VCB", "0001234567", "", note), Err(Note));
        }
        assert!(payload("Vietcombank", "0123456789012345678", "1234567890123", "abcdefghijklmnopqrstuvwxy").is_ok());
    }
}
