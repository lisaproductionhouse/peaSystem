//! The running Google Chrome, stable channel only.

use windows::{
    Win32::System::{
        Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
            TH32CS_SNAPPROCESS,
        },
        RemoteDesktop::ProcessIdToSessionId,
        Threading::{
            GetCurrentProcessId, OpenProcess, PROCESS_NAME_WIN32,
            PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
        },
    },
    core::{Owned, PWSTR},
};

pub fn chrome_running() -> bool {
    !chrome_processes().is_empty()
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
