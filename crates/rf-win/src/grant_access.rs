//! "Continue" on a local folder that answers Access denied, as File Explorer offers for a profile folder on a second drive
//! (issue 2723). Windows' own `icacls.exe` runs with the user's approval (UAC, the "runas" verb) and gives the signed-in account
//! read and list rights on the folder and everything in it; the folder is read again afterwards.
//!
//! This WRITES the folder's permissions, and only after two answers of the user: the program's own question, which says so, and
//! Windows' UAC prompt. Nothing here runs without them.

use std::path::{Path, PathBuf};

use windows::core::{PCWSTR, w};

use crate::wide::wide;

pub enum Outcome {
    Done,
    /// The user said no to Windows' question (UAC).
    Declined,
    Failed,
}

/// Whether `path` is on a local drive by letter (`E:\...`): the case this is for. A server's share asks for a sign-in instead
/// (issue 2587), so it is left out. Pure.
pub fn is_drive_path(path: &Path) -> bool {
    let s = path.to_string_lossy();
    let b = s.as_bytes();
    b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/')
}

/// The arguments for `icacls.exe`: read and list rights for the account `sid`, inherited by everything below (`(OI)(CI)`), set on
/// the whole tree (`/T`), going on past items it cannot change (`/C`), quietly (`/Q`). A path that ends in a backslash (a drive's
/// root) gets a second one, so that the backslash does not escape the closing quote. Pure.
pub fn icacls_args(path: &Path, sid: &str) -> String {
    let mut p = path.to_string_lossy().replace('"', "");
    if p.ends_with('\\') {
        p.push('\\');
    }
    format!("\"{p}\" /grant *{sid}:(OI)(CI)RX /T /C /Q")
}

fn icacls() -> PathBuf {
    // (by its full path in System32, never by a search of PATH)
    let root = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    root.join("System32").join("icacls.exe")
}

/// Gives the signed-in account read access to `path` and what it holds. Windows asks the user first (UAC). Blocks until icacls is
/// done (at most ten minutes: a large profile has many items): call it off the interface's thread.
pub fn grant_read(path: &Path) -> Outcome {
    use windows::Win32::Foundation::{CloseHandle, ERROR_CANCELLED, WAIT_OBJECT_0};
    use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};
    use windows::Win32::UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
    use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
    if !is_drive_path(path) {
        return Outcome::Failed;
    }
    let Some(sid) = crate::dock::startuser::current_sid() else { return Outcome::Failed };
    let file = wide(icacls());
    let args = wide(icacls_args(path, &sid));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(args.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    unsafe {
        if let Err(e) = ShellExecuteExW(&mut info) {
            return if e.code() == ERROR_CANCELLED.to_hresult() { Outcome::Declined } else { Outcome::Failed };
        }
        if info.hProcess.is_invalid() {
            return Outcome::Failed;
        }
        let waited = WaitForSingleObject(info.hProcess, 600_000);
        let mut code = 1u32;
        // (/C goes on past items it cannot change and then ends with a code other than 0; the folder itself may still be open
        // now, so the caller reads it again whatever the code)
        let ok = waited == WAIT_OBJECT_0 && GetExitCodeProcess(info.hProcess, &mut code).is_ok();
        let _ = CloseHandle(info.hProcess);
        if ok { Outcome::Done } else { Outcome::Failed }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_drive_paths_and_a_root_keeps_its_quote() {
        assert!(is_drive_path(Path::new(r"E:\Users\OldUser")));
        assert!(!is_drive_path(Path::new(r"\\server\share\x")));
        assert!(!is_drive_path(Path::new("E:")));
        assert_eq!(icacls_args(Path::new(r"E:\Users\Old User"), "S-1-5-21-1"), r#""E:\Users\Old User" /grant *S-1-5-21-1:(OI)(CI)RX /T /C /Q"#);
        assert_eq!(icacls_args(Path::new(r"E:\"), "S-1-5-21-1"), r#""E:\\" /grant *S-1-5-21-1:(OI)(CI)RX /T /C /Q"#);
    }
}
