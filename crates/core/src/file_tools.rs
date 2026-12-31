//! File-tool decisions and an image-only PDF, independent of Windows.
pub const MAX_FILES: usize = 20;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    Compress,
    Resize(u32),
    Pdf,
}
pub fn eligible(files: &[String]) -> bool {
    !files.is_empty() && files.len() <= MAX_FILES && files.iter().all(|f| crate::stash::is_picture(f))
}
pub struct Page {
    pub w: u32,
    pub h: u32,
    pub jpeg: Vec<u8>,
}
/// A small image-only PDF: WIC supplies RGB JPEGs, one image per A4 page in input order.
pub fn pdf(pages: &[Page]) -> Option<Vec<u8>> {
    use std::io::Write;
    if pages.is_empty()
        || pages.len() > MAX_FILES
        || pages.iter().any(|p| p.w == 0 || p.h == 0 || !p.jpeg.starts_with(&[255, 216]) || !p.jpeg.ends_with(&[255, 217]))
        || pages.iter().try_fold(0usize, |n, p| n.checked_add(p.jpeg.len()))? > 64 * 1024 * 1024
    {
        return None;
    }
    let mut out = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut offsets = Vec::new();
    let mut object = |body: &[u8], stream: Option<&[u8]>| -> Option<()> {
        offsets.push(out.len());
        writeln!(out, "{} 0 obj", offsets.len()).ok()?;
        out.extend_from_slice(body);
        if let Some(bytes) = stream {
            out.extend_from_slice(b"\nstream\n");
            out.extend_from_slice(bytes);
            out.extend_from_slice(b"\nendstream");
        }
        out.extend_from_slice(b"\nendobj\n");
        Some(())
    };
    object(b"<< /Type /Catalog /Pages 2 0 R >>", None)?;
    let kids = (0..pages.len()).map(|i| format!("{} 0 R ", 3 + 3 * i)).collect::<String>();
    object(format!("<< /Type /Pages /Count {} /Kids [{kids}] >>", pages.len()).as_bytes(), None)?;
    for (i, p) in pages.iter().enumerate() {
        let id = 3 + 3 * i;
        let (pw, ph) = if p.w > p.h { (842., 595.) } else { (595., 842.) };
        let scale = ((pw - 48.) / f64::from(p.w)).min((ph - 48.) / f64::from(p.h));
        let (w, h) = (f64::from(p.w) * scale, f64::from(p.h) * scale);
        let (x, y) = ((pw - w) / 2., (ph - h) / 2.);
        object(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {pw} {ph}] /Resources << /XObject << /Im0 {} 0 R >> >> /Contents {} 0 R >>", id + 1, id + 2).as_bytes(), None)?;
        object(
            format!("<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>", p.w, p.h, p.jpeg.len()).as_bytes(),
            Some(&p.jpeg),
        )?;
        let content = format!("q\n{w:.3} 0 0 {h:.3} {x:.3} {y:.3} cm\n/Im0 Do\nQ\n");
        object(format!("<< /Length {} >>", content.len()).as_bytes(), Some(content.as_bytes()))?;
    }
    let xref = out.len();
    writeln!(out, "xref\n0 {}\n0000000000 65535 f ", offsets.len() + 1).ok()?;
    for n in &offsets {
        writeln!(out, "{n:010} 00000 n ").ok()?;
    }
    write!(out, "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", offsets.len() + 1).ok()?;
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_groups_of_images_are_offered_tools() {
        assert!(eligible(&["a.JPG".into(), "b.png".into()]));
        assert!(!eligible(&["a.jpg".into(), "notes.txt".into()]));
        assert!(!eligible(&[]));
        assert!(!eligible(&vec!["a.jpg".into(); MAX_FILES + 1]));
    }
    #[test]
    fn ordered_pages_and_xref() {
        let a = Page { w: 400, h: 200, jpeg: vec![255, 216, 1, 255, 217] };
        let b = Page { w: 100, h: 200, jpeg: vec![255, 216, 2, 255, 217] };
        let data = pdf(&[a, b]).unwrap();
        let text = String::from_utf8_lossy(&data);
        assert!(text.starts_with("%PDF-1.4"));
        assert!(text.contains("/Count 2"));
        assert!(text.contains("/Kids [3 0 R 6 0 R"));
        assert!(data.windows(5).any(|s| s == [255, 216, 1, 255, 217]));
        let xref = text.rsplit_once("startxref\n").unwrap().1.lines().next().unwrap().parse::<usize>().unwrap();
        assert_eq!(&data[xref..xref + 4], b"xref");
        let table = String::from_utf8_lossy(&data[xref..]);
        for (i, row) in table.lines().skip(3).take(8).enumerate() {
            let offset = row[..10].parse::<usize>().unwrap();
            assert!(data[offset..].starts_with(format!("{} 0 obj", i + 1).as_bytes()));
        }
        assert!(pdf(&[]).is_none());
    }
}
