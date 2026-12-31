//! Google Chrome, stable channel only: opening, finding and closing it.

use std::{path::PathBuf, process::Command};

use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, WPARAM},
        System::{
            Diagnostics::ToolHelp::{
                CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
                TH32CS_SNAPPROCESS,
            },
            RemoteDesktop::ProcessIdToSessionId,
            Threading::{
                GetCurrentProcessId, OpenProcess, PROCESS_NAME_WIN32,
                PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE, QueryFullProcessImageNameW,
                TerminateProcess,
            },
        },
        UI::WindowsAndMessaging::{
            EnumWindows, GW_OWNER, GetWindow, GetWindowThreadProcessId, IsWindowVisible,
            PostMessageW, WM_CLOSE,
        },
    },
    core::{BOOL, Owned, PWSTR},
};

pub fn chrome_running() -> bool {
    !chrome_processes().is_empty()
}

/// Opens a window of the profile in this folder, in the running Chrome or a
/// new one.
pub fn open_chrome_profile(folder: &str) -> bool {
    chrome_program().is_some_and(|chrome| {
        let switch = format!("--profile-directory={folder}");
        Command::new(chrome).arg(switch).spawn().is_ok()
    })
}

/// The running Chrome's program, or else the installed one.
fn chrome_program() -> Option<PathBuf> {
    let running = chrome_processes().into_iter().find_map(image_path);
    running.map(PathBuf::from).or_else(installed_program)
}

fn installed_program() -> Option<PathBuf> {
    const KEY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\chrome.exe";
    [
        windows_registry::CURRENT_USER,
        windows_registry::LOCAL_MACHINE,
    ]
    .iter()
    .filter_map(|root| root.open(KEY).and_then(|key| key.get_string("")).ok())
    .map(PathBuf::from)
    .find(|path| path.is_file())
}

pub fn chrome_has_windows() -> bool {
    !chrome_windows().is_empty()
}

/// Asks each window to close, as its X button does, so Chrome can save.
pub fn close_chrome_windows() {
    for window in chrome_windows() {
        unsafe { PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)).ok() };
    }
}

/// Ends what is left of Chrome.
pub fn end_chrome() {
    for id in chrome_processes() {
        if let Ok(process) = unsafe { OpenProcess(PROCESS_TERMINATE, false, id) } {
            let process = unsafe { Owned::new(process) };
            unsafe { TerminateProcess(*process, 1).ok() };
        }
    }
}

/// The visible top-level windows of Chrome.
fn chrome_windows() -> Vec<HWND> {
    let mut search = (chrome_processes(), Vec::new());
    let pointer = LPARAM(&raw mut search as isize);
    unsafe { EnumWindows(Some(collect), pointer).ok() };
    search.1
}

unsafe extern "system" fn collect(window: HWND, search: LPARAM) -> BOOL {
    // SAFETY: `chrome_windows` passes a pointer to this pair for the whole call.
    let (ids, found) = unsafe { &mut *(search.0 as *mut (Vec<u32>, Vec<HWND>)) };
    let mut id = 0;
    unsafe { GetWindowThreadProcessId(window, Some(&mut id)) };
    // A window of its own, not a menu or tooltip that another one owns.
    let top = unsafe { GetWindow(window, GW_OWNER) }.is_err();
    if top && ids.contains(&id) && unsafe { IsWindowVisible(window) }.as_bool() {
        found.push(window);
    }
    true.into()
}

/// Ids of the Chrome processes of this user session.
fn chrome_processes() -> Vec<u32> {
    let mut found = Vec::new();
    let mut session = 0;
    let Ok(snapshot) = (unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }) else {
        return found;
    };
    let snapshot = unsafe { Owned::new(snapshot) };
    if unsafe { ProcessIdToSessionId(GetCurrentProcessId(), &mut session) }.is_err() {
        return found;
    }
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    let mut more = unsafe { Process32FirstW(*snapshot, &mut entry) };
    while more.is_ok() {
        let name = &entry.szExeFile;
        let length = name.iter().position(|&c| c == 0).unwrap_or(name.len());
        if String::from_utf16_lossy(&name[..length]).eq_ignore_ascii_case("chrome.exe")
            && is_ours(entry.th32ProcessID, session)
        {
            found.push(entry.th32ProcessID);
        }
        more = unsafe { Process32NextW(*snapshot, &mut entry) };
    }
    found
}

/// In this session, and not Chrome Beta, Canary or another program's copy.
fn is_ours(id: u32, session: u32) -> bool {
    let mut its = 0;
    if unsafe { ProcessIdToSessionId(id, &mut its) }.is_err() || its != session {
        return false;
    }
    // As the script does: a path that cannot be read counts as Chrome.
    image_path(id).is_none_or(|path| {
        path.to_ascii_lowercase()
            .contains(r"\google\chrome\application\")
    })
}

fn image_path(id: u32) -> Option<String> {
    unsafe {
        let process = Owned::new(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?);
        let mut buffer = [0u16; 1024];
        let mut length = buffer.len() as u32;
        let text = PWSTR(buffer.as_mut_ptr());
        QueryFullProcessImageNameW(*process, PROCESS_NAME_WIN32, text, &mut length).ok()?;
        Some(String::from_utf16_lossy(&buffer[..length as usize]))
    }
}
