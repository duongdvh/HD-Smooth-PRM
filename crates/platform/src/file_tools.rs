//! On-demand file transformations. Never open an input for writing.
use crate::image;
use smooth_core::file_tools::{self, Operation, Page};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[derive(Default, Debug)]
pub struct Report {
    pub created: Vec<String>,
    pub skipped: usize,
    pub failed: usize,
}

fn folder(parent: &Path) -> io::Result<PathBuf> {
    for n in 1..=1000 {
        let name = if n == 1 { "Smooth output".into() } else { format!("Smooth output {n}") };
        let p = parent.join(name);
        match fs::create_dir(&p) {
            Ok(()) => return Ok(p),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    Err(io::ErrorKind::AlreadyExists.into())
}

fn write_new(path: &Path, data: &[u8]) -> io::Result<()> {
    let mut file = File::create_new(path)?;
    let result = file.write_all(data);
    drop(file);
    if result.is_err() {
        let _ = fs::remove_file(path);
    }
    result
}

fn load(path: &str, max: u32) -> Option<(image::Pixels, u64)> {
    let p = Path::new(path);
    if !p.is_absolute() {
        return None;
    }
    let m = fs::metadata(p).ok()?;
    if !m.is_file() || m.len() > 128 * 1024 * 1024 {
        return None;
    }
    Some((image::load_for_tools(path, max).ok()?, m.len()))
}

/// One new directory per request, next to the first image. Failure never replaces a source or an existing result.
pub fn run(files: &[String], op: Operation) -> Report {
    let mut report = Report::default();
    if !file_tools::eligible(files) || matches!(op, Operation::Resize(n) if !matches!(n, 1280 | 1920)) {
        report.failed = files.len();
        return report;
    }
    let Some(parent) = Path::new(&files[0]).parent().filter(|p| p.is_absolute()) else {
        report.failed = files.len();
        return report;
    };
    let Ok(dir) = folder(parent) else {
        report.failed = files.len();
        return report;
    };
    if op == Operation::Pdf {
        // All pages or no PDF; a missing/corrupt image must not silently drop a page.
        let result = (|| {
            let mut pages = Vec::new();
            let mut bytes = 0usize;
            for path in files {
                let (p, _) = load(path, 2400)?;
                let (w, h) = (p.w, p.h);
                let jpeg = image::jpeg(p, 0.85).ok()?;
                bytes = bytes.checked_add(jpeg.len())?;
                if bytes > 64 * 1024 * 1024 {
                    return None;
                }
                pages.push(Page { w, h, jpeg });
            }
            let data = file_tools::pdf(&pages)?;
            let path = dir.join("images.pdf");
            write_new(&path, &data).ok()?;
            Some(path)
        })();
        if let Some(path) = result {
            report.created.push(path.to_string_lossy().into_owned());
        } else {
            report.failed = files.len();
        }
    } else {
        for (i, source) in files.iter().enumerate() {
            let max = if let Operation::Resize(n) = op { n } else { 0 };
            let Some((p, original_bytes)) = load(source, max) else {
                report.failed += 1;
                continue;
            };
            let (suffix, data) = match op {
                Operation::Compress => ("compressed.jpg", image::jpeg(p, 0.75)),
                Operation::Resize(_) => ("resized.png", image::png(&p)),
                Operation::Pdf => unreachable!(),
            };
            let Ok(data) = data else {
                report.failed += 1;
                continue;
            };
            if op == Operation::Compress && data.len() as u64 >= original_bytes {
                report.skipped += 1;
                continue;
            }
            let stem: String = Path::new(source).file_stem().and_then(|s| s.to_str()).unwrap_or("image").chars().take(70).collect();
            let path = dir.join(format!("{:02}-{stem}-{suffix}", i + 1));
            if write_new(&path, &data).is_ok() {
                report.created.push(path.to_string_lossy().into_owned());
            } else {
                report.failed += 1;
            }
        }
    }
    if report.created.is_empty() {
        let _ = fs::remove_dir(&dir);
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
    #[test]
    fn converts_real_images_without_replacing_sources_or_outputs() {
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok().unwrap() };
        let root = std::env::temp_dir().join(format!("smooth-file-tools-{}-{}", std::process::id(), crate::util::now()));
        fs::create_dir(&root).unwrap();
        let source = root.join("input.png");
        let mut seed = 42u32;
        let mut pixels = image::Pixels { w: 1600, h: 120, bgra: vec![0; 1600 * 120 * 4] };
        for q in pixels.bgra.as_chunks_mut::<4>().0 {
            for c in &mut q[..3] {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                *c = (seed >> 24) as u8;
            }
            q[3] = 255;
        }
        image::save_png(&source, &pixels).unwrap();
        let original = fs::read(&source).unwrap();
        assert!(write_new(&source, b"replacement").is_err());
        assert_eq!(fs::read(&source).unwrap(), original);
        let files = vec![source.to_string_lossy().into_owned()];
        let reserved = root.join("Smooth output");
        fs::create_dir(&reserved).unwrap();
        fs::write(reserved.join("keep.txt"), b"keep").unwrap();
        let resize = run(&files, Operation::Resize(1280));
        assert_eq!(resize.created.len(), 1, "{resize:?}");
        let scaled = image::load(&resize.created[0], 0).unwrap();
        assert_eq!((scaled.w, scaled.h), (1280, 96));
        let compressed = run(&files, Operation::Compress);
        assert_eq!(compressed.created.len(), 1, "{compressed:?}");
        assert!(fs::metadata(&compressed.created[0]).unwrap().len() < original.len() as u64);
        let jpeg = image::load(&compressed.created[0], 0).unwrap();
        assert_eq!((jpeg.w, jpeg.h), (pixels.w, pixels.h));
        let pdf = run(&[files[0].clone(), files[0].clone()], Operation::Pdf);
        assert_eq!(pdf.created.len(), 1, "{pdf:?}");
        assert!(String::from_utf8_lossy(&fs::read(&pdf.created[0]).unwrap()).contains("/Count 2"));
        assert_eq!(fs::read(&source).unwrap(), original);
        assert_eq!(fs::read(reserved.join("keep.txt")).unwrap(), b"keep");
        assert_ne!(Path::new(&resize.created[0]).parent(), Path::new(&compressed.created[0]).parent());
        let invalid = root.join("bad.png");
        fs::write(&invalid, b"not an image").unwrap();
        let bad = run(&[files[0].clone(), invalid.to_string_lossy().into_owned()], Operation::Pdf);
        assert!(bad.created.is_empty() && bad.failed == 2);
        assert_eq!(fs::read(&invalid).unwrap(), b"not an image");
        for p in resize.created.iter().chain(&compressed.created).chain(&pdf.created) {
            let path = Path::new(p);
            fs::remove_file(path).unwrap();
            fs::remove_dir(path.parent().unwrap()).unwrap();
        }
        fs::remove_file(reserved.join("keep.txt")).unwrap();
        fs::remove_dir(reserved).unwrap();
        fs::remove_file(source).unwrap();
        fs::remove_file(invalid).unwrap();
        fs::remove_dir(root).unwrap();
        unsafe { CoUninitialize() };
    }
}
