use smooth_core::stash::{Stash, StashKind, TextTool};
use smooth_platform::clipboard::{self, Clip};
use std::process::Command;
use windows::core::w;
use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, WS_POPUP};

#[test]
#[ignore = "writes to the system clipboard; run on a disposable Windows desktop"]
fn paste_transformed_text_into_another_process() {
    let mut stash = Stash::default();
    stash.push(StashKind::Text("MỞ file:/C:/TaiLieu/ABC".into()), 1, None);
    stash.items[0].pinned = true;
    let original = stash.items.clone();
    let result = stash.items[0].transformed(TextTool::Lower).unwrap();

    // Windows requires an owner for the data published after EmptyClipboard.
    let owner = unsafe { CreateWindowExW(Default::default(), w!("STATIC"), None, WS_POPUP, 0, 0, 1, 1, None, None, None, None) }.unwrap();
    let written = clipboard::write(owner.0 as isize, &Clip::Text(result));
    assert!(written);
    let reader = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-STA", "-Command"])
        .arg(
            r#"
            $ErrorActionPreference = 'Stop'
            Add-Type -AssemblyName System.Windows.Forms
            $editor = New-Object System.Windows.Forms.TextBox
            try {
                $null = $editor.Handle
                $editor.Paste()
                if ($editor.Text -cne $env:EXPECTED_PASTE) { throw "Unexpected pasted text: '$($editor.Text)'" }
            } finally { $editor.Dispose() }
        "#,
        )
        .env("EXPECTED_PASTE", "mở file:/C:/TaiLieu/ABC")
        .output()
        .unwrap();
    unsafe { DestroyWindow(owner) }.unwrap();
    assert!(reader.status.success(), "{}", String::from_utf8_lossy(&reader.stderr));
    assert_eq!(stash.items, original);
}
