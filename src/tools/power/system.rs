//! Lời gọi Windows: thực hiện tác vụ nguồn và đo thời gian máy rảnh.
use std::{
    io::Error,
    mem,
    ptr::{null, null_mut},
    time::Duration,
};

use windows_sys::Win32::{
    Foundation::{CloseHandle, ERROR_SUCCESS, GetLastError},
    Security::{
        AdjustTokenPrivileges, LookupPrivilegeValueW, SE_PRIVILEGE_ENABLED, SE_SHUTDOWN_NAME,
        TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES, TOKEN_QUERY,
    },
    System::{
        Power::{
            GetPwrCapabilities, IsPwrHibernateAllowed, SYSTEM_POWER_CAPABILITIES, SetSuspendState,
        },
        Shutdown::{
            EWX_LOGOFF, EWX_POWEROFF, EWX_REBOOT, EWX_SHUTDOWN, ExitWindowsEx, LockWorkStation,
            SHTDN_REASON_FLAG_PLANNED,
        },
        SystemInformation::GetTickCount,
        Threading::{GetCurrentProcess, OpenProcessToken},
    },
    UI::{
        Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
        WindowsAndMessaging::{HWND_BROADCAST, PostMessageW, SC_MONITORPOWER, WM_SYSCOMMAND},
    },
};

use super::model::PowerAction;

/// Giá trị trong winuser.h: đóng ứng dụng kể cả khi còn dữ liệu chưa lưu.
const EWX_FORCE: u32 = 0x4;

pub fn run(action: PowerAction, force: bool) -> Result<(), String> {
    use PowerAction::*;
    if matches!(action, Shutdown | Restart | Hibernate | Sleep) {
        enable_shutdown_privilege()?;
    }
    let force = if force { EWX_FORCE } else { 0 };
    let exit = |flags: u32| unsafe { ExitWindowsEx(flags | force, SHTDN_REASON_FLAG_PLANNED) != 0 };
    let ok = match action {
        Shutdown => exit(EWX_SHUTDOWN | EWX_POWEROFF),
        Restart => exit(EWX_REBOOT),
        SignOut => exit(EWX_LOGOFF),
        Hibernate => unsafe { SetSuspendState(true.into(), false.into(), false.into()) as u8 != 0 },
        // Máy Modern Standby không có S1–S3: tắt màn hình để máy vào chế độ chờ.
        Sleep if modern_standby() => unsafe {
            PostMessageW(HWND_BROADCAST, WM_SYSCOMMAND, SC_MONITORPOWER as usize, 2) != 0
        },
        Sleep => unsafe { SetSuspendState(false.into(), false.into(), false.into()) as u8 != 0 },
        Lock => unsafe { LockWorkStation() != 0 },
    };
    if ok { Ok(()) } else { Err(Error::last_os_error().to_string()) }
}

pub fn hibernate_available() -> bool {
    unsafe { IsPwrHibernateAllowed() as u8 != 0 }
}

/// Thời gian từ lần cuối người dùng chạm bàn phím hoặc chuột.
pub fn idle_time() -> Duration {
    let mut info = LASTINPUTINFO {
        cbSize: mem::size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    unsafe {
        if GetLastInputInfo(&mut info) == 0 {
            return Duration::ZERO;
        }
        Duration::from_millis(GetTickCount().wrapping_sub(info.dwTime).into())
    }
}

fn modern_standby() -> bool {
    unsafe {
        let mut caps: SYSTEM_POWER_CAPABILITIES = mem::zeroed();
        GetPwrCapabilities(&mut caps) as u8 != 0 && caps.AoAc as u8 != 0
    }
}

/// Tắt máy, khởi động lại và ngủ cần quyền SeShutdownPrivilege.
fn enable_shutdown_privilege() -> Result<(), String> {
    unsafe {
        let mut token = null_mut();
        let access = TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY;
        if OpenProcessToken(GetCurrentProcess(), access, &mut token) == 0 {
            return Err(Error::last_os_error().to_string());
        }
        let mut privileges: TOKEN_PRIVILEGES = mem::zeroed();
        privileges.PrivilegeCount = 1;
        privileges.Privileges[0].Attributes = SE_PRIVILEGE_ENABLED;
        LookupPrivilegeValueW(null(), SE_SHUTDOWN_NAME, &mut privileges.Privileges[0].Luid);
        AdjustTokenPrivileges(token, 0, &privileges, 0, null_mut(), null_mut());
        let result = if GetLastError() == ERROR_SUCCESS {
            Ok(())
        } else {
            Err(Error::last_os_error().to_string())
        };
        CloseHandle(token);
        result
    }
}
