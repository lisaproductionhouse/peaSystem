//! Google Chrome, stable channel only: opening, finding and closing it.

use std::{path::PathBuf, process::Command};

use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, WPARAM},
        Storage::EnhancedStorage::PKEY_AppUserModel_ID,
        System::{
            Com::StructuredStorage::PropVariantToBSTR,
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
        UI::{
            Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow},
            WindowsAndMessaging::{
                EnumWindows, GW_OWNER, GetClassNameW, GetWindow, GetWindowThreadProcessId,
                IsIconic, IsWindowVisible, PostMessageW, SW_RESTORE, SetForegroundWindow,
                ShowWindowAsync, WM_CLOSE,
            },
        },
    },
    core::{BOOL, Owned, PWSTR},
};

use super::com::Com;
use crate::chrome::is_profile_window;

pub fn chrome_running() -> bool {
    !chrome_processes().is_empty()
}

/// Brings the profile's window to the front, or opens one if it has none.
///
/// Returns whether that worked, and an account of what was found for the log.
/// Call it between app updates, as it reaches into other processes' windows.
pub fn open_chrome_profile(folder: &str) -> (bool, String) {
    let _com = Com::init();
    let mut report = format!(
        "profile folder: {folder}\nChrome processes: {}\n",
        chrome_processes().len()
    );
    let mut target = None;
    // Front to back, so the first match is the window used last.
    for window in all_chrome_windows() {
        let (class, shown) = (class_name(window), is_shown(window));
        if !shown && !class.starts_with("Chrome_WidgetWin") {
            continue;
        }
        let app_id = app_id(window);
        let matches = shown
            && app_id
                .as_ref()
                .is_ok_and(|id| is_profile_window(id, folder));
        let mark = if matches { "  <- match" } else { "" };
        report.push_str(&format!(
            "window {:?} class={class} shown={shown} app_id={app_id:?}{mark}\n",
            window.0
        ));
        if matches && target.is_none() {
            target = Some(window);
        }
    }

    let done = match target {
        Some(window) => {
            let raised = bring_forward(window);
            report.push_str(&format!("brought to the front: {raised}\n"));
            true
        }
        None => {
            let launched = launch(folder);
            report.push_str(&format!("no window matched, launched Chrome: {launched}\n"));
            launched
        }
    };
    (done, report)
}

/// The taskbar identity Chrome gives a window, which names its profile.
fn app_id(window: HWND) -> windows::core::Result<String> {
    unsafe {
        let store: IPropertyStore = SHGetPropertyStoreForWindow(window)?;
        let value = store.GetValue(&PKEY_AppUserModel_ID)?;
        Ok(PropVariantToBSTR(&value)?.to_string())
    }
}

fn bring_forward(window: HWND) -> bool {
    unsafe {
        if IsIconic(window).as_bool() {
            // Async, so that a hung Chrome cannot hang this app.
            let _ = ShowWindowAsync(window, SW_RESTORE);
        }
        SetForegroundWindow(window).as_bool()
    }
}

/// Opens a window of the profile, in the running Chrome or a new one.
fn launch(folder: &str) -> bool {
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

/// The windows of Chrome that a person sees.
fn chrome_windows() -> Vec<HWND> {
    let mut windows = all_chrome_windows();
    windows.retain(|&window| is_shown(window));
    windows
}

/// A window of its own on screen or minimised, not a menu or tooltip that
/// another one owns.
fn is_shown(window: HWND) -> bool {
    let top = unsafe { GetWindow(window, GW_OWNER) }.is_err();
    top && unsafe { IsWindowVisible(window) }.as_bool()
}

fn class_name(window: HWND) -> String {
    let mut buffer = [0u16; 256];
    let length = unsafe { GetClassNameW(window, &mut buffer) };
    String::from_utf16_lossy(&buffer[..length.max(0) as usize])
}

/// Every top-level window of Chrome's processes, front to back.
fn all_chrome_windows() -> Vec<HWND> {
    let mut search = (chrome_processes(), Vec::new());
    let pointer = LPARAM(&raw mut search as isize);
    unsafe { EnumWindows(Some(collect), pointer).ok() };
    search.1
}

unsafe extern "system" fn collect(window: HWND, search: LPARAM) -> BOOL {
    // SAFETY: `all_chrome_windows` passes a pointer to this pair for the whole call.
    let (ids, found) = unsafe { &mut *(search.0 as *mut (Vec<u32>, Vec<HWND>)) };
    let mut id = 0;
    unsafe { GetWindowThreadProcessId(window, Some(&mut id)) };
    if ids.contains(&id) {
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
