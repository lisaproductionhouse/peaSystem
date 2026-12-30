//! Shut down, restart, sign out, sleep, hibernate, lock, screen-off and keep-awake.

use windows::{
    Win32::{
        Foundation::{GetLastError, HANDLE, LPARAM, WPARAM},
        Security::{
            AdjustTokenPrivileges, LookupPrivilegeValueW, SE_PRIVILEGE_ENABLED, SE_SHUTDOWN_NAME,
            TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES, TOKEN_QUERY,
        },
        System::{
            Power::{
                GetPwrCapabilities, IsPwrHibernateAllowed, PowerCreateRequest,
                PowerRequestExecutionRequired, PowerRequestSystemRequired, PowerSetRequest,
                SYSTEM_POWER_CAPABILITIES, SetSuspendState,
            },
            Shutdown::{
                EWX_FORCEIFHUNG, EWX_LOGOFF, EWX_POWEROFF, EWX_REBOOT, EWX_SHUTDOWN,
                EXIT_WINDOWS_FLAGS, ExitWindowsEx, LockWorkStation, SHTDN_REASON_FLAG_PLANNED,
            },
            SystemServices::POWER_REQUEST_CONTEXT_VERSION,
            Threading::{
                GetCurrentProcess, OpenProcessToken, POWER_REQUEST_CONTEXT_SIMPLE_STRING,
                REASON_CONTEXT, REASON_CONTEXT_0,
            },
        },
        UI::WindowsAndMessaging::{HWND_BROADCAST, PostMessageW, SC_MONITORPOWER, WM_SYSCOMMAND},
    },
    core::{Error, Owned, PCWSTR, PWSTR, Result},
};

pub fn shutdown() -> Result<()> {
    enable_shutdown_privilege()?;
    exit_windows(EWX_SHUTDOWN | EWX_POWEROFF)
}

pub fn restart() -> Result<()> {
    enable_shutdown_privilege()?;
    exit_windows(EWX_REBOOT)
}

pub fn sign_out() -> Result<()> {
    exit_windows(EWX_LOGOFF)
}

pub fn lock() -> Result<()> {
    unsafe { LockWorkStation() }
}

pub fn sleep() -> Result<()> {
    // Modern Standby PCs have no classic sleep state: switching the screen off
    // is what sends them into standby.
    if modern_standby() {
        display_off()
    } else {
        suspend(false)
    }
}

pub fn hibernate() -> Result<()> {
    suspend(true)
}

pub fn display_off() -> Result<()> {
    const OFF: isize = 2;
    unsafe {
        PostMessageW(
            Some(HWND_BROADCAST),
            WM_SYSCOMMAND,
            WPARAM(SC_MONITORPOWER as usize),
            LPARAM(OFF),
        )
    }
}

pub fn hibernate_available() -> bool {
    unsafe { IsPwrHibernateAllowed() }
}

/// Stops Windows from sleeping by itself for as long as this value lives; the
/// screen may still turn off.
///
/// Sleep the user asks for (power button, lid, Start menu) still happens, and on
/// battery a Modern Standby PC gives up five minutes after its sleep timeout.
pub struct KeepAwake {
    /// Closing the handle withdraws the requests.
    _request: Owned<HANDLE>,
}

impl KeepAwake {
    /// `reason` is what `powercfg /requests` lists for the app.
    pub fn request(reason: &str) -> Option<Self> {
        let mut reason: Vec<u16> = reason.encode_utf16().chain([0]).collect();
        let context = REASON_CONTEXT {
            Version: POWER_REQUEST_CONTEXT_VERSION,
            Flags: POWER_REQUEST_CONTEXT_SIMPLE_STRING,
            Reason: REASON_CONTEXT_0 {
                SimpleReasonString: PWSTR(reason.as_mut_ptr()),
            },
        };
        unsafe {
            let request = Owned::new(PowerCreateRequest(&context).ok()?);
            PowerSetRequest(*request, PowerRequestSystemRequired).ok()?;
            // Modern Standby also suspends apps once the screen is off. Older
            // PCs do not need this, so it is fine for it to fail.
            PowerSetRequest(*request, PowerRequestExecutionRequired).ok();
            Some(Self { _request: request })
        }
    }
}

/// Force-closes only apps that have stopped responding. An app that is asking
/// to save its work can still hold up the shutdown.
fn exit_windows(how: EXIT_WINDOWS_FLAGS) -> Result<()> {
    unsafe { ExitWindowsEx(how | EWX_FORCEIFHUNG, SHTDN_REASON_FLAG_PLANNED) }
}

fn suspend(hibernate: bool) -> Result<()> {
    enable_shutdown_privilege()?;
    // Not forced, and wake timers stay enabled.
    if unsafe { SetSuspendState(hibernate, false, false) } {
        Ok(())
    } else {
        Err(Error::from_thread())
    }
}

fn modern_standby() -> bool {
    let mut capabilities = SYSTEM_POWER_CAPABILITIES::default();
    unsafe { GetPwrCapabilities(&mut capabilities) && capabilities.AoAc }
}

/// Shutting down, restarting and suspending need SeShutdownPrivilege switched on.
fn enable_shutdown_privilege() -> Result<()> {
    unsafe {
        let mut token = HANDLE::default();
        let access = TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY;
        OpenProcessToken(GetCurrentProcess(), access, &mut token)?;
        // Closes the handle when dropped.
        let token = Owned::new(token);

        let mut privileges = TOKEN_PRIVILEGES {
            PrivilegeCount: 1,
            ..Default::default()
        };
        let privilege = &mut privileges.Privileges[0];
        privilege.Attributes = SE_PRIVILEGE_ENABLED;
        LookupPrivilegeValueW(PCWSTR::null(), SE_SHUTDOWN_NAME, &mut privilege.Luid)?;
        AdjustTokenPrivileges(*token, false, Some(&privileges), 0, None, None)?;
        // That call succeeds even when nothing was granted; the last error tells.
        GetLastError().ok()
    }
}
