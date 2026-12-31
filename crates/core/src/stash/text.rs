//! Explicit clipboard conversions. Only the result goes to the system clipboard.
use super::{StashItem, StashKind};
use crate::search::fold;

#[derive(Clone, Copy)]
pub enum TextTool {
    Telex,
    Unaccent,
    Upper,
    Lower,
}

impl StashItem {
    pub fn text_for_tools(&self) -> Option<&str> {
        let StashKind::Text(text) = &self.kind else { return None };
        (self.color().is_none() && parts(text).any(|(plain, s)| plain && s.contains(char::is_alphabetic))).then_some(text)
    }

    pub fn transformed(&self, tool: TextTool) -> Option<String> {
        let text = self.text_for_tools()?;
        let mut out = String::with_capacity(text.len());
        for (plain, part) in parts(text) {
            if !plain {
                out.push_str(part);
                continue;
            }
            match tool {
                TextTool::Telex => telex(part, &mut out),
                TextTool::Unaccent => unaccent(part, &mut out),
                TextTool::Upper => out.push_str(&part.to_uppercase()),
                TextTool::Lower => out.push_str(&part.to_lowercase()),
            }
        }
        (out != *text).then_some(out)
    }
}

// Ignore complete source lines, but allow ordinary words beside an address or inline code.
fn parts(text: &str) -> impl Iterator<Item = (bool, &str)> {
    let mut fence = None;
    text.split_inclusive('\n')
        .map(move |line| {
            let s = line.trim_start();
            if let Some(mark) = ["```", "~~~"].into_iter().find(|mark| s.starts_with(mark)) {
                if fence.is_none() {
                    fence = Some(mark);
                } else if fence == Some(mark) {
                    fence = None;
                }
                return (false, line);
            }
            (fence.is_none() && !code_line(line), line)
        })
        .flat_map(|(plain, line)| {
            line.split_inclusive('`').enumerate().flat_map(move |(i, chunk)| chunk.split_inclusive(char::is_whitespace).map(move |w| (plain && i % 2 == 0 && !address(w.trim_end()), w)))
        })
}

fn code_line(line: &str) -> bool {
    let s = line.trim_start();
    if line.starts_with("    ") || line.starts_with('\t') || ["//", "/*", "#", "--"].iter().any(|p| s.starts_with(p)) {
        return true;
    }
    let first = s.split_whitespace().next().unwrap_or_default();
    if first.len() <= 8
        && matches!(
            first.to_ascii_lowercase().as_str(),
            "select"
                | "insert"
                | "delete"
                | "update"
                | "import"
                | "from"
                | "if"
                | "while"
                | "for"
                | "return"
                | "const"
                | "let"
                | "var"
                | "fn"
                | "def"
                | "class"
                | "function"
                | "use"
                | "pub"
                | "export"
        )
    {
        return true;
    }
    s.split('`').step_by(2).flat_map(str::split_whitespace).any(|w| {
        // A dotted call such as console.log(...) can otherwise look like a domain.
        w.split_once('(').is_some_and(|(name, _)| !name.contains("://") && name.ends_with(char::is_alphanumeric))
            || (!address(w) && (w.contains(['=', '{', '}', '[', ']', '<', '>', '\\', '$', '_', '|']) || w.starts_with("//") || w.ends_with(';')))
    })
}

fn address(word: &str) -> bool {
    let token = word.trim_start_matches(|c: char| !c.is_alphanumeric());
    let file_url = token.get(..6).is_some_and(|prefix| prefix.eq_ignore_ascii_case("file:/"));
    file_url || word.contains('@') || word.contains("://") || word.trim_matches(|c: char| !c.is_alphanumeric()).contains('.') || word.starts_with("localhost:")
}

fn unaccent(s: &str, out: &mut String) {
    let mut vowel = false;
    for c in s.chars() {
        if vowel && matches!(c, '\u{300}' | '\u{301}' | '\u{302}' | '\u{303}' | '\u{306}' | '\u{309}' | '\u{31b}' | '\u{323}') {
            continue;
        }
        let lower = c.to_lowercase().next().unwrap_or(c);
        vowel = if c.is_ascii() { "aeiouy".contains(lower) } else { VOWELS.iter().any(|row| row.contains(lower)) };
        if c.is_ascii() || !(vowel || lower == 'đ') {
            out.push(c);
            continue;
        }
        let base = fold(c);
        out.push(if c.is_uppercase() { base.to_ascii_uppercase() } else { base });
    }
}

fn telex(mut s: &str, out: &mut String) {
    while !s.is_empty() {
        let end = s.find(|c: char| !c.is_alphanumeric() && !('\u{300}'..='\u{36f}').contains(&c)).unwrap_or(s.len());
        let word = &s[..end];
        if let Some(decoded) = syllable(word) {
            out.push_str(&decoded);
        } else {
            out.push_str(word);
        }
        s = &s[end..];
        if let Some(c) = s.chars().next() {
            out.push(c);
            s = &s[c.len_utf8()..];
        }
    }
}

const VOWELS: [&str; 12] = ["aáàảãạ", "ăắằẳẵặ", "âấầẩẫậ", "eéèẻẽẹ", "êếềểễệ", "iíìỉĩị", "oóòỏõọ", "ôốồổỗộ", "ơớờởỡợ", "uúùủũụ", "ưứừửữự", "yýỳỷỹỵ"];

fn syllable(word: &str) -> Option<String> {
    if !(2..=12).contains(&word.len()) || !word.bytes().all(|b| b.is_ascii_alphabetic()) {
        return None;
    }
    if word.eq_ignore_ascii_case("dd") {
        return Some(if word.starts_with('D') { "Đ" } else { "đ" }.into());
    }
    let upper = word.bytes().all(|b| b.is_ascii_uppercase());
    if !upper && word[if word.starts_with("DD") { 2 } else { 1 }..].contains(char::is_uppercase) {
        return None;
    }
    let mut s = word.to_ascii_lowercase();
    // These common English words also look like a syllable with a tone key.
    if matches!(s.as_str(), "rust" | "test" | "this" | "his" | "is" | "of" | "or" | "us" | "for" | "bus" | "has" | "was" | "yes") {
        return None;
    }
    // The tone key can precede the final consonant or follow it.
    let start = s.find(['a', 'e', 'i', 'o', 'u', 'y'])?;
    let tone = if let Some(pos) = s[start..].find(['s', 'f', 'r', 'x', 'j']) { "sfrxj".find(s.remove(start + pos))? + 1 } else { 0 };
    for (keys, letter) in [("dd", "đ"), ("aa", "â"), ("aw", "ă"), ("ee", "ê"), ("oo", "ô"), ("ow", "ơ"), ("uw", "ư")] {
        if s.contains(keys) {
            s = s.replace(keys, letter);
        }
    }
    if !s.starts_with("qu") && !s.ends_with("uơ") && s.contains("uơ") {
        s = s.replace("uơ", "ươ");
    }
    if s.contains("ưo") {
        s = s.replace("ưo", "ươ");
    }
    if s.eq_ignore_ascii_case(word) {
        return None;
    }

    let vowel = |c: char| "aăâeêioôơuưy".contains(c);
    let first = if (s.starts_with("qu") || s.starts_with("gi")) && s[2..].starts_with(vowel) { 2 } else { s.find(vowel)? };
    let end = s[first..].find(|c| !vowel(c)).map_or(s.len(), |n| first + n);
    let tail = &s[end..];
    if !matches!(
        &s[..first],
        "" | "b" | "c" | "ch" | "d" | "đ" | "g" | "gh" | "gi" | "h" | "k" | "kh" | "l" | "m" | "n" | "ng" | "ngh" | "nh" | "p" | "ph" | "qu" | "r" | "s" | "t" | "th" | "tr" | "v" | "x"
    ) || !matches!(tail, "" | "c" | "ch" | "m" | "n" | "ng" | "nh" | "p" | "t")
    {
        return None;
    }
    let vowels = &s[first..end];
    let count = vowels.chars().count();
    if count > 3 {
        return None;
    }
    if tone != 0 {
        // ê and ơ carry the tone. Otherwise closed syllables stress the last vowel,
        // open pairs the first (hóa, thủy), and open triples the middle.
        let index = vowels.find(['ê', 'ơ']).unwrap_or_else(|| {
            let n = if tail.is_empty() { count.saturating_sub(2) } else { count - 1 };
            vowels.char_indices().nth(n).unwrap().0
        });
        let c = vowels[index..].chars().next()?;
        let marked = VOWELS.iter().find(|row| row.starts_with(c))?.chars().nth(tone)?;
        s.replace_range(first + index..first + index + c.len_utf8(), &marked.to_string());
    }
    if upper {
        Some(s.to_uppercase())
    } else if word.as_bytes()[0].is_ascii_uppercase() {
        Some(crate::i18n::capital(&s))
    } else {
        Some(s)
    }
}

#[cfg(test)]
mod tests {
    use super::{TextTool::*, *};
    use crate::stash::Stash;

    fn check(tool: TextTool, input: &str, expected: &str) {
        let mut stash = Stash { most: Some(1), ..Default::default() };
        stash.push(StashKind::Text(input.into()), 1, None);
        stash.items[0].pinned = true;
        let original = stash.items[0].clone();
        let item = &stash.items[0];
        assert_eq!(item.transformed(tool).as_deref(), (input != expected).then_some(expected), "{input}");
        assert_eq!(stash.items, [original]);
    }

    #[test]
    fn fixes_telex_without_reformatting() {
        check(Telex, "tieengs Vieetj", "tiếng Việt");
        check(Telex, "  TOOI yeeu!\r\nXin chaof, Vieejt Nam 🇻🇳", "  TÔI yêu!\r\nXin chào, Việt Nam 🇻🇳");
        check(Telex, "DDawng, dduwowngf, dduowngf, ddieenj, nguowif, huowngs", "Đăng, đường, đường, điện, người, hướng");
        check(Telex, "dd DD Dd / Tooi yeeu tieengs Vieetj", "đ Đ Đ / Tôi yêu tiếng Việt");
        check(Telex, "as af ar ax aj / aaw", "á à ả ã ạ / aaw");
        check(Telex, "quas gif giuwx truwowngf khuya hojc Vieetj", "quá gì giữ trường khuya học Việt");
        check(Telex, "Tôi thích Rust, Windows, class, test, book, https và 123", "Tôi thích Rust, Windows, class, test, book, https và 123");
    }

    #[test]
    fn accents_and_case_preserve_whitespace_and_other_scripts() {
        check(Unaccent, "ĐẶNG  Thị\tHải Dương\r\nCa\u{300}i đa\u{323}\u{306}t 🙂 日本", "DANG  Thi\tHai Duong\r\nCai dat 🙂 日本");
        check(Unaccent, "Đâ\u{301}t, n\u{303} / α\u{301}", "Dat, n\u{303} / α\u{301}");
        check(Upper, "Đường tới Huế!", "ĐƯỜNG TỚI HUẾ!");
        check(Lower, "ĐƯỜNG TỚI HUẾ!", "đường tới huế!");
        check(Upper, "ĐÃ VIẾT HOA", "ĐÃ VIẾT HOA");
    }

    #[test]
    fn keeps_links_mail_and_code_verbatim() {
        for tool in [Telex, Unaccent, Upper, Lower] {
            for text in [
                "https://VíDụ.vn/Tieengs?q=abc",
                "foo.dev/Đẹp",
                "A.Vieetj+abc@Example.com",
                "let name = \"Tieengs Việt\";",
                "print('Vieetj')",
                "console.log('Tieengs Vieetj')",
                "// docs.example.com Tieengs",
                "x = 2 + 3",
                "<span>Vieetj Nam</span>",
                "SELECT Tên FROM Users",
                "#AabBCc",
                "```rust\nTieengs Việt\n```",
            ] {
                check(tool, text, text);
            }
        }
        check(Lower, "MỞ file:/C:/TaiLieu/ABC", "mở file:/C:/TaiLieu/ABC");
        check(Upper, "mở (FiLe:/C:/TaiLieu/abc)", "MỞ (FiLe:/C:/TaiLieu/abc)");
        let protected = "https://x.vn/Đỏ?q=Ab&lang=VI A.B@Example.vn `let x = 'Xin';`";
        check(Upper, &format!("chào {protected} nhé"), &format!("CHÀO {protected} NHÉ"));
        check(Telex, "Vieetj\nconst a = 'Vieetj';\nchaof", "Việt\nconst a = 'Vieetj';\nchào");
        check(Lower, "GỬI\n```js\nABC\n```\nĐÂY", "gửi\n```js\nABC\n```\nđây");
    }

    #[test]
    fn non_text_items_are_never_converted() {
        let mut s = Stash::default();
        for kind in [StashKind::Code { code: "ABC123".into(), from: "App".into() }, StashKind::Image("Ảnh.png".into()), StashKind::Files(vec!["Ví dụ".into()])] {
            s.push(kind, 1, None);
            assert!(s.items[0].transformed(Lower).is_none());
        }
    }
}
