#![windows_subsystem = "windows"]

mod config;
mod i18n;
mod report;
mod ui;
mod updater;

use std::mem::size_of;
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering};
use std::sync::Mutex;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

use windows_sys::Win32::Foundation::{
    GetLastError, ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS, HWND, LPARAM, LRESULT, POINT, WPARAM,
};
use windows_sys::Win32::Graphics::Gdi::DeleteObject;
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
use windows_sys::Win32::System::Threading::{
    CreateMutexW, GetCurrentThread, GetCurrentThreadId, SetThreadPriority,
    THREAD_PRIORITY_TIME_CRITICAL,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY,
    KEYEVENTF_KEYUP, VK_DIVIDE, VK_DOWN, VK_LEFT, VK_NUMLOCK, VK_RIGHT, VK_UP,
};
use windows_sys::Win32::UI::Shell::{
    ShellExecuteW, Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE,
    NIM_MODIFY, NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CallNextHookEx, ChangeWindowMessageFilterEx, CreateIconFromResourceEx,
    CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DispatchMessageW, FindWindowW,
    GetCursorPos, GetMessageW, GetSystemMetrics, KillTimer, MessageBoxW, PeekMessageW,
    PostMessageW, PostQuitMessage, PostThreadMessageW, RegisterClassExW, RegisterWindowMessageW,
    SetForegroundWindow, SetMenuItemBitmaps, SetTimer, SetWindowsHookExW, TrackPopupMenu,
    TranslateMessage, UnhookWindowsHookEx, HICON, HMENU, IDYES, KBDLLHOOKSTRUCT, LR_DEFAULTCOLOR,
    MB_ICONERROR, MB_ICONINFORMATION, MB_ICONQUESTION, MB_OK, MB_YESNO, MF_BYCOMMAND, MF_CHECKED,
    MF_SEPARATOR, MF_STRING, MF_UNCHECKED, MSG, MSGFLT_ALLOW, PM_NOREMOVE, SM_CXSMICON,
    TPM_BOTTOMALIGN, TPM_LEFTALIGN, WH_KEYBOARD_LL, WM_APP, WM_COMMAND, WM_DESTROY, WM_KEYDOWN,
    WM_KEYUP, WM_LBUTTONUP, WM_QUIT, WM_RBUTTONUP, WM_SYSKEYDOWN, WM_SYSKEYUP, WM_TIMER,
    WNDCLASSEXW,
};

use config::{is_valid_numpad_non_extended, AppConfig};
use i18n::{resolve_lang, tr};
use ui::{
    clear_rebind, current_rebind, init_panel, refresh_panel, set_update_status, show_panel,
    PanelCallbacks, RebindTarget,
};
use updater::{check_github_release, download_update_file, ReleaseInfo, UpdateCheckResult};

const WM_TRAYICON: u32 = WM_APP + 1;
const WM_TOGGLE_HOOK: u32 = WM_APP + 2;
const WM_REBIND_DONE: u32 = WM_APP + 3;
const WM_UPDATE_RESULT: u32 = WM_APP + 4;
const WM_SHOW_PANEL: u32 = WM_APP + 5;
const WM_SEND_KEY: u32 = WM_APP + 6;
const WM_UPDATE_PROGRESS: u32 = WM_APP + 7;
const WM_UPDATE_DOWNLOAD_DONE: u32 = WM_APP + 8;
const WM_REINSTALL_HOOK: u32 = WM_APP + 9;
const WM_DRIVER_KEYS_UPDATED: u32 = WM_APP + 10;

const WM_POWERBROADCAST: u32 = 0x0218;
const PBT_APMRESUMESUSPEND: usize = 0x0007;
const PBT_APMRESUMEAUTOMATIC: usize = 0x0012;

const IDM_PANEL: usize = 1001;
const IDM_TOGGLE: usize = 1002;
const IDM_PRESET_8546: usize = 1003;
const IDM_PRESET_8246: usize = 1004;
const IDM_LOCK_OTHERS: usize = 1005;
const IDM_STARTUP: usize = 1006;
const IDM_CHECK_UPDATE: usize = 1007;
const IDM_EXIT: usize = 1008;

const LLKHF_EXTENDED: u32 = 0x01;
const LLKHF_INJECTED: u32 = 0x10;

static ICON_ON_BYTES: &[u8] = include_bytes!("../assets/logo.ico");
static ICON_OFF_BYTES: &[u8] = include_bytes!("../assets/logo_off.ico");

static ENABLED: AtomicBool = AtomicBool::new(true);
static STARTUP_CACHED: AtomicBool = AtomicBool::new(false);
static DRIVER_CACHED: AtomicBool = AtomicBool::new(false);
static DRIVER_PENDING_REBOOT: AtomicBool = AtomicBool::new(false);
static REBINDING: AtomicBool = AtomicBool::new(false);
static UPDATING: AtomicBool = AtomicBool::new(false);
static LAST_HOOK_TICK: AtomicU32 = AtomicU32::new(0);
static SCAN_UP: AtomicU32 = AtomicU32::new(0x48);
static SCAN_DOWN: AtomicU32 = AtomicU32::new(0x4C);
static SCAN_LEFT: AtomicU32 = AtomicU32::new(0x4B);
static SCAN_RIGHT: AtomicU32 = AtomicU32::new(0x4D);
static HOTKEY_VK: AtomicU32 = AtomicU32::new(0x78);
static LOCK_OTHER_NUMPAD: AtomicBool = AtomicBool::new(true);
static HELD_ARROWS: AtomicU8 = AtomicU8::new(0);
static LAST_ARROW_TICK: [AtomicU32; 4] = [
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
];
static BOOT_DRIVER_MAP: [AtomicU32; 4] = [
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
];
static HOTKEY_HELD: AtomicBool = AtomicBool::new(false);
static SENDER_TID: AtomicU32 = AtomicU32::new(0);
static HOOK_TID: AtomicU32 = AtomicU32::new(0);
static CONFIG: Mutex<Option<AppConfig>> = Mutex::new(None);
static PENDING_UPDATE: Mutex<Option<(bool, Option<ReleaseInfo>, String)>> = Mutex::new(None);
static PENDING_DL_RESULT: Mutex<Option<(Result<String, String>, String)>> = Mutex::new(None);

static mut MAIN_HWND: HWND = null_mut();
static mut HOOK_HANDLE: windows_sys::Win32::UI::WindowsAndMessaging::HHOOK = null_mut();
static mut ICON_ON: HICON = null_mut();
static mut ICON_OFF: HICON = null_mut();
static mut TASKBAR_CREATED_MSG: u32 = 0;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn copy_tip(dst: &mut [u16; 128], text: &str) {
    dst.fill(0);
    for (i, ch) in text.encode_utf16().take(127).enumerate() {
        dst[i] = ch;
    }
}

fn get_config_copy() -> AppConfig {
    CONFIG
        .lock()
        .ok()
        .and_then(|g| g.clone())
        .unwrap_or_default()
}

fn sync_hook_atomics(cfg: &AppConfig) {
    SCAN_UP.store(cfg.scan_up, Ordering::Relaxed);
    SCAN_DOWN.store(cfg.scan_down, Ordering::Relaxed);
    SCAN_LEFT.store(cfg.scan_left, Ordering::Relaxed);
    SCAN_RIGHT.store(cfg.scan_right, Ordering::Relaxed);
    HOTKEY_VK.store(cfg.hotkey_vk, Ordering::Relaxed);
    LOCK_OTHER_NUMPAD.store(cfg.lock_other_numpad, Ordering::Relaxed);
}

fn save_config(cfg: AppConfig) {
    let keys_changed = SCAN_UP.load(Ordering::Relaxed) != cfg.scan_up
        || SCAN_DOWN.load(Ordering::Relaxed) != cfg.scan_down
        || SCAN_LEFT.load(Ordering::Relaxed) != cfg.scan_left
        || SCAN_RIGHT.load(Ordering::Relaxed) != cfg.scan_right;
    sync_hook_atomics(&cfg);
    cfg.save();
    let had_prev = if let Ok(mut g) = CONFIG.lock() {
        let existed = g.is_some();
        *g = Some(cfg.clone());
        existed
    } else {
        false
    };
    if had_prev && keys_changed && is_driver_mode_enabled() {
        let hex = build_scancode_map_hex(cfg.scan_up, cfg.scan_down, cfg.scan_left, cfg.scan_right);
        let ok = Command::new("reg.exe")
            .args([
                "add",
                r"HKLM\SYSTEM\CurrentControlSet\Control\Keyboard Layout",
                "/v",
                "Scancode Map",
                "/t",
                "REG_BINARY",
                "/d",
                &hex,
                "/f",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        if ok {
            DRIVER_PENDING_REBOOT.store(true, Ordering::Relaxed);
            unsafe {
                if !MAIN_HWND.is_null() {
                    PostMessageW(MAIN_HWND, WM_DRIVER_KEYS_UPDATED, 0, 0);
                }
            }
        }
    }
}

unsafe fn enable_dark_context_menu() {
    let ux = wide("uxtheme.dll");
    let h = LoadLibraryW(ux.as_ptr());
    if !h.is_null() {
        // Ordinal 135: SetPreferredAppMode(AllowDark = 2)
        if let Some(p) = GetProcAddress(h, 135usize as *const u8) {
            let f: extern "system" fn(i32) -> i32 = std::mem::transmute(p);
            f(2);
        }
        // Ordinal 136: FlushMenuThemes()
        if let Some(p) = GetProcAddress(h, 136usize as *const u8) {
            let f: extern "system" fn() = std::mem::transmute(p);
            f();
        }
    }
}

unsafe fn load_small_icon_from_ico(ico: &[u8]) -> HICON {
    let target = GetSystemMetrics(SM_CXSMICON).max(16) as u32;
    if ico.len() < 6 {
        return null_mut();
    }
    let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    let mut best_offset = 0usize;
    let mut best_size = 0usize;
    let mut best_diff = u32::MAX;

    for i in 0..count {
        let base = 6 + i * 16;
        if base + 16 > ico.len() {
            break;
        }
        let w = if ico[base] == 0 { 256 } else { ico[base] as u32 };
        let diff = w.abs_diff(target);
        let bytes_in_res = u32::from_le_bytes([
            ico[base + 8],
            ico[base + 9],
            ico[base + 10],
            ico[base + 11],
        ]) as usize;
        let offset = u32::from_le_bytes([
            ico[base + 12],
            ico[base + 13],
            ico[base + 14],
            ico[base + 15],
        ]) as usize;

        if offset + bytes_in_res <= ico.len() && diff < best_diff {
            best_diff = diff;
            best_offset = offset;
            best_size = bytes_in_res;
        }
    }

    if best_size == 0 {
        return null_mut();
    }

    CreateIconFromResourceEx(
        ico[best_offset..best_offset + best_size].as_ptr(),
        best_size as u32,
        1,
        0x00030000,
        target as i32,
        target as i32,
        LR_DEFAULTCOLOR,
    )
}

unsafe fn update_tray(nid_action: u32) -> bool {
    let enabled = ENABLED.load(Ordering::Relaxed);
    let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = MAIN_HWND;
    nid.uID = 1;
    nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    nid.uCallbackMessage = WM_TRAYICON;
    nid.hIcon = if enabled { ICON_ON } else { ICON_OFF };
    let cfg = get_config_copy();
    let t = tr(resolve_lang(&cfg.language));
    copy_tip(&mut nid.szTip, if enabled { t.tray_on } else { t.tray_off });
    Shell_NotifyIconW(nid_action, &nid) != 0
}

unsafe fn ensure_numlock_off() {
    if (GetKeyState(VK_NUMLOCK as i32) & 0x0001) != 0 {
        let mut inputs: [INPUT; 2] = std::mem::zeroed();
        inputs[0].r#type = INPUT_KEYBOARD;
        inputs[0].Anonymous = INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VK_NUMLOCK,
                wScan: 0x45,
                dwFlags: KEYEVENTF_EXTENDEDKEY,
                time: 0,
                dwExtraInfo: 0,
            },
        };
        inputs[1].r#type = INPUT_KEYBOARD;
        inputs[1].Anonymous = INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VK_NUMLOCK,
                wScan: 0x45,
                dwFlags: KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP,
                time: 0,
                dwExtraInfo: 0,
            },
        };
        SendInput(2, inputs.as_ptr(), size_of::<INPUT>() as i32);
    }
}

unsafe fn send_arrow_key(vk: u16, scan: u16, is_key_up: bool) {
    let mut flags = KEYEVENTF_EXTENDEDKEY;
    if is_key_up {
        flags |= KEYEVENTF_KEYUP;
    }
    let input = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    SendInput(1, &input, size_of::<INPUT>() as i32);
}

unsafe fn send_arrow_async(vk: u16, scan: u16, is_key_up: bool) {
    let tid = SENDER_TID.load(Ordering::Acquire);
    if tid != 0 {
        let packed = (vk as usize) | ((scan as usize) << 16);
        let up = if is_key_up { 1isize } else { 0isize };
        if PostThreadMessageW(tid, WM_SEND_KEY, packed, up) != 0 {
            return;
        }
    }
    send_arrow_key(vk, scan, is_key_up);
}

unsafe fn release_held_arrows() {
    let held = HELD_ARROWS.swap(0, Ordering::Relaxed);
    if held == 0 {
        return;
    }
    let pairs = [
        (1u8, VK_UP, 0x48u16),
        (2u8, VK_DOWN, 0x50u16),
        (4u8, VK_LEFT, 0x4Bu16),
        (8u8, VK_RIGHT, 0x4Du16),
    ];
    for (bit, vk, scan) in pairs {
        if (held & bit) != 0 {
            send_arrow_async(vk, scan, true);
        }
    }
}

fn spawn_sender_thread() {
    let (tx, rx) = std::sync::mpsc::sync_channel::<u32>(1);
    std::thread::spawn(move || unsafe {
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL);
        let mut msg: MSG = std::mem::zeroed();
        PeekMessageW(&mut msg, null_mut(), 0, 0, PM_NOREMOVE);
        let tid = GetCurrentThreadId();
        SENDER_TID.store(tid, Ordering::Release);
        let _ = tx.send(tid);
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if msg.message == WM_SEND_KEY {
                let vk = (msg.wParam & 0xFFFF) as u16;
                let scan = ((msg.wParam >> 16) & 0xFFFF) as u16;
                let is_up = msg.lParam != 0;
                send_arrow_key(vk, scan, is_up);
            }
        }
        SENDER_TID.store(0, Ordering::Release);
    });
    let _ = rx.recv();
}

fn request_reinstall_hook() {
    let tid = HOOK_TID.load(Ordering::Acquire);
    if tid != 0 {
        unsafe {
            PostThreadMessageW(tid, WM_REINSTALL_HOOK, 0, 0);
        }
    }
}

fn spawn_hook_thread(hinstance: windows_sys::Win32::Foundation::HMODULE) -> bool {
    let hinst_raw = hinstance as usize;
    let (tx, rx) = std::sync::mpsc::sync_channel::<bool>(1);
    std::thread::spawn(move || unsafe {
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL);
        let mut msg: MSG = std::mem::zeroed();
        PeekMessageW(&mut msg, null_mut(), 0, 0, PM_NOREMOVE);
        let mut h = SetWindowsHookExW(
            WH_KEYBOARD_LL,
            Some(hook_proc),
            hinst_raw as windows_sys::Win32::Foundation::HMODULE,
            0,
        );
        if h.is_null() {
            let _ = tx.send(false);
            return;
        }
        HOOK_HANDLE = h;
        HOOK_TID.store(GetCurrentThreadId(), Ordering::Release);
        let _ = tx.send(true);
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if msg.message == WM_REINSTALL_HOOK
                && HELD_ARROWS.load(Ordering::Relaxed) == 0
                && !REBINDING.load(Ordering::Relaxed)
            {
                let new_h = SetWindowsHookExW(
                    WH_KEYBOARD_LL,
                    Some(hook_proc),
                    hinst_raw as windows_sys::Win32::Foundation::HMODULE,
                    0,
                );
                if !new_h.is_null() {
                    let old_h = h;
                    h = new_h;
                    HOOK_HANDLE = new_h;
                    UnhookWindowsHookEx(old_h);
                }
            }
        }
        UnhookWindowsHookEx(h);
        HOOK_HANDLE = null_mut();
        HOOK_TID.store(0, Ordering::Release);
    });
    rx.recv().unwrap_or(false)
}

fn query_startup_task() -> bool {
    Command::new("schtasks.exe")
        .args(["/Query", "/TN", "numpad2arrow"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn is_startup_enabled() -> bool {
    STARTUP_CACHED.load(Ordering::Relaxed)
}

fn toggle_startup() {
    if is_startup_enabled() {
        let _ = Command::new("schtasks.exe")
            .args(["/Delete", "/TN", "numpad2arrow", "/F"])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
    } else if let Ok(exe) = std::env::current_exe() {
        let xml_path = std::env::temp_dir().join("numpad2arrow_task.xml");
        let exe_str = exe.display().to_string();
        let dir_str = exe.parent().map(|p| p.display().to_string()).unwrap_or_default();
        let xml = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-16\"?>\r\n\
            <Task version=\"1.2\" xmlns=\"http://schemas.microsoft.com/windows/2004/02/mit/task\">\r\n\
              <Triggers><LogonTrigger><Enabled>true</Enabled></LogonTrigger></Triggers>\r\n\
              <Principals><Principal id=\"Author\"><LogonType>InteractiveToken</LogonType><RunLevel>HighestAvailable</RunLevel></Principal></Principals>\r\n\
              <Settings>\r\n\
                <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>\r\n\
                <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>\r\n\
                <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>\r\n\
                <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>\r\n\
                <AllowStartOnDemand>true</AllowStartOnDemand>\r\n\
                <Enabled>true</Enabled>\r\n\
              </Settings>\r\n\
              <Actions Context=\"Author\"><Exec><Command>\"{}\"</Command><Arguments>--autostart</Arguments><WorkingDirectory>{}</WorkingDirectory></Exec></Actions>\r\n\
            </Task>",
            exe_str.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;"),
            dir_str.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;"),
        );
        let utf16: Vec<u8> = std::iter::once(0xFEFFu16)
            .chain(xml.encode_utf16())
            .flat_map(|u| u.to_le_bytes())
            .collect();
        if std::fs::write(&xml_path, utf16).is_ok() {
            let xml_arg = xml_path.display().to_string();
            let _ = Command::new("schtasks.exe")
                .args(["/Create", "/TN", "numpad2arrow", "/XML", &xml_arg, "/F"])
                .creation_flags(CREATE_NO_WINDOW)
                .output();
            let _ = std::fs::remove_file(&xml_path);
        } else {
            let tr = format!("\"{}\"", exe_str);
            let _ = Command::new("schtasks.exe")
                .args(["/Create", "/TN", "numpad2arrow", "/TR", &tr, "/SC", "ONLOGON", "/RL", "HIGHEST", "/F"])
                .creation_flags(CREATE_NO_WINDOW)
                .output();
        }
    }
    STARTUP_CACHED.store(query_startup_task(), Ordering::Relaxed);
}

fn parse_scancode_map_hex(hex: &str) -> [u32; 4] {
    let mut map = [0u32; 4];
    let clean: String = hex.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    if clean.len() < 32 {
        return map;
    }
    let bytes: Vec<u8> = (0..clean.len() / 2)
        .filter_map(|i| u8::from_str_radix(&clean[i * 2..i * 2 + 2], 16).ok())
        .collect();
    if bytes.len() < 16 {
        return map;
    }
    let mut off = 12usize;
    while off + 4 <= bytes.len() {
        let tgt_sc = bytes[off];
        let tgt_ext = bytes[off + 1];
        let src_sc = bytes[off + 2] as u32;
        let src_ext = bytes[off + 3];
        if tgt_sc == 0 && tgt_ext == 0 && src_sc == 0 && src_ext == 0 {
            break;
        }
        if tgt_ext == 0xE0 && src_ext == 0x00 && is_valid_numpad_non_extended(src_sc) {
            match tgt_sc {
                0x48 => map[0] = src_sc,
                0x50 => map[1] = src_sc,
                0x4B => map[2] = src_sc,
                0x4D => map[3] = src_sc,
                _ => {}
            }
        }
        off += 4;
    }
    map
}

fn query_scancode_map_hex() -> Option<String> {
    let out = Command::new("reg.exe")
        .args([
            "query",
            r"HKLM\SYSTEM\CurrentControlSet\Control\Keyboard Layout",
            "/v",
            "Scancode Map",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        if let Some(idx) = line.find("REG_BINARY") {
            let hex = line[idx + "REG_BINARY".len()..].trim();
            if !hex.is_empty() {
                return Some(hex.to_string());
            }
        }
    }
    None
}

fn query_driver_mode() -> bool {
    query_scancode_map_hex().is_some()
}

fn load_boot_driver_map() -> bool {
    if let Some(hex) = query_scancode_map_hex() {
        let parsed = parse_scancode_map_hex(&hex);
        for i in 0..4 {
            BOOT_DRIVER_MAP[i].store(parsed[i], Ordering::Relaxed);
        }
        true
    } else {
        for slot in &BOOT_DRIVER_MAP {
            slot.store(0, Ordering::Relaxed);
        }
        false
    }
}

fn is_driver_mode_enabled() -> bool {
    DRIVER_CACHED.load(Ordering::Relaxed)
}

fn is_driver_pending_reboot() -> bool {
    DRIVER_PENDING_REBOOT.load(Ordering::Relaxed)
}

fn restart_windows_now() {
    let _ = Command::new("shutdown.exe")
        .args(["/r", "/t", "0"])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
}

fn build_scancode_map_hex(up: u32, down: u32, left: u32, right: u32) -> String {
    // Scancode Map format:
    // 8 bytes zero header | 4 bytes entry count (5 = 4 mappings + null terminator) |
    // each entry: 2 bytes target (LE: 0x48 0xE0 = E048 Up) + 2 bytes source (LE: scan 0x00) |
    // 4 bytes null terminator
    format!(
        "00000000000000000500000048e0{:02x}0050e0{:02x}004be0{:02x}004de0{:02x}0000000000",
        up & 0xFF,
        down & 0xFF,
        left & 0xFF,
        right & 0xFF
    )
}

fn toggle_driver_mode() {
    let cfg = get_config_copy();
    let t = tr(resolve_lang(&cfg.language));
    let key = r"HKLM\SYSTEM\CurrentControlSet\Control\Keyboard Layout";
    let currently_on = is_driver_mode_enabled();
    let ok = if currently_on {
        Command::new("reg.exe")
            .args(["delete", key, "/v", "Scancode Map", "/f"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    } else {
        let hex = build_scancode_map_hex(cfg.scan_up, cfg.scan_down, cfg.scan_left, cfg.scan_right);
        Command::new("reg.exe")
            .args(["add", key, "/v", "Scancode Map", "/t", "REG_BINARY", "/d", &hex, "/f"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    };
    DRIVER_CACHED.store(query_driver_mode(), Ordering::Relaxed);
    unsafe {
        let cap = wide("Numpad Arrow");
        if ok {
            DRIVER_PENDING_REBOOT.store(true, Ordering::Relaxed);
            refresh_panel();
            let msg = wide(if currently_on { t.driver_off_msg } else { t.driver_on_msg });
            if MessageBoxW(MAIN_HWND, msg.as_ptr(), cap.as_ptr(), MB_YESNO | MB_ICONQUESTION) == IDYES {
                restart_windows_now();
            }
        } else {
            let msg = wide(t.driver_err_msg);
            MessageBoxW(MAIN_HWND, msg.as_ptr(), cap.as_ptr(), MB_OK | MB_ICONERROR);
        }
    }
}

fn trigger_update_check(silent_if_ok: bool) {
    if UPDATING.load(Ordering::Relaxed) {
        return;
    }
    let cfg = get_config_copy();
    let t = tr(resolve_lang(&cfg.language));
    let repo = cfg.github_repo;
    if !silent_if_ok {
        set_update_status(t.checking_upd.to_string());
    }
    std::thread::spawn(move || {
        let res = check_github_release(&repo, env!("CARGO_PKG_VERSION"));
        let payload = match res {
            UpdateCheckResult::UpdateAvailable(info) => {
                let status = format!("{}: {}", t.update_found_short, info.version);
                (silent_if_ok, Some(info), status)
            }
            UpdateCheckResult::UpToDate(tag) => (
                silent_if_ok,
                None,
                format!("{} ({})", t.up_to_date, tag),
            ),
            UpdateCheckResult::Error(err) => (silent_if_ok, None, err),
        };
        if let Ok(mut g) = PENDING_UPDATE.lock() {
            *g = Some(payload);
        }
        unsafe {
            if !MAIN_HWND.is_null() {
                PostMessageW(MAIN_HWND, WM_UPDATE_RESULT, 0, 0);
            }
        }
    });
}

fn start_auto_update(info: ReleaseInfo) {
    if UPDATING.swap(true, Ordering::Relaxed) {
        return;
    }
    let cfg = get_config_copy();
    let t = tr(resolve_lang(&cfg.language));
    set_update_status(format!("{} 0%", t.updating_dl));

    std::thread::spawn(move || {
        let safe_ver: String = info
            .version
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-')
            .collect();
        let dest = std::env::temp_dir().join(format!("Numpad2Arrow-Update-{safe_ver}.exe"));
        let res = download_update_file(
            &info.download_url,
            &dest,
            info.sha256.as_deref(),
            |pct| unsafe {
                if !MAIN_HWND.is_null() {
                    PostMessageW(MAIN_HWND, WM_UPDATE_PROGRESS, pct as WPARAM, 0);
                }
            },
        );
        let outcome = res.map(|_| dest.display().to_string());
        if let Ok(mut g) = PENDING_DL_RESULT.lock() {
            *g = Some((outcome, info.html_url));
        }
        UPDATING.store(false, Ordering::Relaxed);
        unsafe {
            if !MAIN_HWND.is_null() {
                PostMessageW(MAIN_HWND, WM_UPDATE_DOWNLOAD_DONE, 0, 0);
            }
        }
    });
}

fn toggle_enabled_fn() {
    unsafe {
        let next = !ENABLED.load(Ordering::Relaxed);
        ENABLED.store(next, Ordering::Relaxed);
        if !next {
            release_held_arrows();
        } else {
            request_reinstall_hook();
            if get_config_copy().auto_numlock_off {
                ensure_numlock_off();
            }
        }
        update_tray(NIM_MODIFY);
        refresh_panel();
    }
}

unsafe fn show_context_menu(hwnd: HWND) {
    let menu: HMENU = CreatePopupMenu();
    let enabled = ENABLED.load(Ordering::Relaxed);
    let cfg = get_config_copy();
    let t = tr(resolve_lang(&cfg.language));

    let bmp_panel = ui::render_menu_icon(0);
    let bmp_upd = ui::render_menu_icon(1);
    let bmp_exit = ui::render_menu_icon(2);

    let panel_lbl = wide(t.menu_panel);
    AppendMenuW(menu, MF_STRING, IDM_PANEL, panel_lbl.as_ptr());
    if !bmp_panel.is_null() {
        SetMenuItemBitmaps(menu, IDM_PANEL as u32, MF_BYCOMMAND, bmp_panel, bmp_panel);
    }
    AppendMenuW(menu, MF_SEPARATOR, 0, null());

    let toggle_lbl = wide(if enabled { t.status_on } else { t.status_off });
    AppendMenuW(
        menu,
        MF_STRING | if enabled { MF_CHECKED } else { MF_UNCHECKED },
        IDM_TOGGLE,
        toggle_lbl.as_ptr(),
    );

    let is_8546 = cfg.scan_up == 0x48
        && cfg.scan_down == 0x4C
        && cfg.scan_left == 0x4B
        && cfg.scan_right == 0x4D;
    let is_8246 = cfg.scan_up == 0x48
        && cfg.scan_down == 0x50
        && cfg.scan_left == 0x4B
        && cfg.scan_right == 0x4D;

    let p1_lbl = wide(t.menu_preset_8546);
    AppendMenuW(
        menu,
        MF_STRING | if is_8546 { MF_CHECKED } else { MF_UNCHECKED },
        IDM_PRESET_8546,
        p1_lbl.as_ptr(),
    );
    let p2_lbl = wide(t.menu_preset_8246);
    AppendMenuW(
        menu,
        MF_STRING | if is_8246 { MF_CHECKED } else { MF_UNCHECKED },
        IDM_PRESET_8246,
        p2_lbl.as_ptr(),
    );

    AppendMenuW(menu, MF_SEPARATOR, 0, null());

    let lock_lbl = wide(t.menu_lock_others);
    AppendMenuW(
        menu,
        MF_STRING | if cfg.lock_other_numpad { MF_CHECKED } else { MF_UNCHECKED },
        IDM_LOCK_OTHERS,
        lock_lbl.as_ptr(),
    );

    let startup_lbl = wide(t.menu_startup);
    AppendMenuW(
        menu,
        MF_STRING | if is_startup_enabled() { MF_CHECKED } else { MF_UNCHECKED },
        IDM_STARTUP,
        startup_lbl.as_ptr(),
    );

    let upd_lbl = wide(t.menu_check_upd);
    AppendMenuW(menu, MF_STRING, IDM_CHECK_UPDATE, upd_lbl.as_ptr());
    if !bmp_upd.is_null() {
        SetMenuItemBitmaps(menu, IDM_CHECK_UPDATE as u32, MF_BYCOMMAND, bmp_upd, bmp_upd);
    }

    AppendMenuW(menu, MF_SEPARATOR, 0, null());

    let exit_lbl = wide(t.menu_exit);
    AppendMenuW(menu, MF_STRING, IDM_EXIT, exit_lbl.as_ptr());
    if !bmp_exit.is_null() {
        SetMenuItemBitmaps(menu, IDM_EXIT as u32, MF_BYCOMMAND, bmp_exit, bmp_exit);
    }

    let mut pt = POINT { x: 0, y: 0 };
    GetCursorPos(&mut pt);
    SetForegroundWindow(hwnd);
    TrackPopupMenu(
        menu,
        TPM_LEFTALIGN | TPM_BOTTOMALIGN,
        pt.x,
        pt.y,
        0,
        hwnd,
        null(),
    );
    DestroyMenu(menu);
    if !bmp_panel.is_null() {
        DeleteObject(bmp_panel);
    }
    if !bmp_upd.is_null() {
        DeleteObject(bmp_upd);
    }
    if !bmp_exit.is_null() {
        DeleteObject(bmp_exit);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HookAction {
    Pass,
    Suppress,
    SendArrow { vk: u16, scan: u16, is_up: bool },
}

#[inline(always)]
fn decide_hook_action(vk: u32, scan: u32, is_extended: bool, is_up: bool, tick_ms: u32) -> HookAction {
    if !ENABLED.load(Ordering::Relaxed) {
        return HookAction::Pass;
    }

    let lock_other = LOCK_OTHER_NUMPAD.load(Ordering::Relaxed);
    if !is_extended {
        let mapped = if scan == SCAN_UP.load(Ordering::Relaxed) {
            Some((VK_UP, 0x48u16, 1u8, 0usize))
        } else if scan == SCAN_DOWN.load(Ordering::Relaxed) {
            Some((VK_DOWN, 0x50u16, 2u8, 1usize))
        } else if scan == SCAN_LEFT.load(Ordering::Relaxed) {
            Some((VK_LEFT, 0x4Bu16, 4u8, 2usize))
        } else if scan == SCAN_RIGHT.load(Ordering::Relaxed) {
            Some((VK_RIGHT, 0x4Du16, 8u8, 3usize))
        } else {
            None
        };

        if let Some((arrow_vk, arrow_scan, bit, idx)) = mapped {
            if is_up {
                HELD_ARROWS.fetch_and(!bit, Ordering::Relaxed);
                return HookAction::SendArrow {
                    vk: arrow_vk,
                    scan: arrow_scan,
                    is_up: true,
                };
            }
            let prev = HELD_ARROWS.fetch_or(bit, Ordering::Relaxed);
            let last_ms = LAST_ARROW_TICK[idx].swap(tick_ms, Ordering::Relaxed);
            let is_recent_repeat = (prev & bit) != 0 && tick_ms.wrapping_sub(last_ms) < 250;
            if !is_recent_repeat || prev.count_ones() <= 1 {
                return HookAction::SendArrow {
                    vk: arrow_vk,
                    scan: arrow_scan,
                    is_up: false,
                };
            }
            return HookAction::Suppress;
        }

        if lock_other && is_valid_numpad_non_extended(scan) {
            return HookAction::Suppress;
        }
    } else if lock_other && scan == 0x1C {
        return HookAction::Suppress;
    }

    if lock_other && (vk == VK_DIVIDE as u32 || vk == VK_NUMLOCK as u32) {
        return HookAction::Suppress;
    }

    HookAction::Pass
}

unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let msg = wparam as u32;
        let is_down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
        let is_up = msg == WM_KEYUP || msg == WM_SYSKEYUP;

        if is_down || is_up {
            let kb = &*(lparam as *const KBDLLHOOKSTRUCT);
            LAST_HOOK_TICK.store(kb.time, Ordering::Relaxed);

            if (kb.flags & LLKHF_INJECTED) == 0 {
                // Click-to-Rebind capture mode
                if REBINDING.load(Ordering::Relaxed) && is_down {
                    if kb.vkCode == 0x1B {
                        // ESC cancels rebind
                        PostMessageW(MAIN_HWND, WM_REBIND_DONE, 0, 0);
                        return 1;
                    }
                    let target = current_rebind();
                    let is_extended = (kb.flags & LLKHF_EXTENDED) != 0;
                    if target == RebindTarget::Hotkey {
                        let mut cfg = get_config_copy();
                        cfg.hotkey_vk = kb.vkCode;
                        save_config(cfg);
                        PostMessageW(MAIN_HWND, WM_REBIND_DONE, 0, 0);
                        return 1;
                    } else {
                        let resolved_scan = if !is_extended && is_valid_numpad_non_extended(kb.scanCode) {
                            Some(kb.scanCode)
                        } else if is_extended {
                            let slot = match kb.scanCode {
                                0x48 => Some(0usize),
                                0x50 => Some(1usize),
                                0x4B => Some(2usize),
                                0x4D => Some(3usize),
                                _ => None,
                            };
                            slot.and_then(|i| {
                                let orig = BOOT_DRIVER_MAP[i].load(Ordering::Relaxed);
                                if orig != 0 && is_valid_numpad_non_extended(orig) {
                                    Some(orig)
                                } else {
                                    None
                                }
                            })
                        } else {
                            None
                        };
                        if let Some(new_sc) = resolved_scan {
                            let mut cfg = get_config_copy();
                            let old_sc = match target {
                                RebindTarget::Up => cfg.scan_up,
                                RebindTarget::Down => cfg.scan_down,
                                RebindTarget::Left => cfg.scan_left,
                                RebindTarget::Right => cfg.scan_right,
                                _ => 0,
                            };
                            // Swap if another direction already uses this scan code
                            if target != RebindTarget::Up && cfg.scan_up == new_sc {
                                cfg.scan_up = old_sc;
                            }
                            if target != RebindTarget::Down && cfg.scan_down == new_sc {
                                cfg.scan_down = old_sc;
                            }
                            if target != RebindTarget::Left && cfg.scan_left == new_sc {
                                cfg.scan_left = old_sc;
                            }
                            if target != RebindTarget::Right && cfg.scan_right == new_sc {
                                cfg.scan_right = old_sc;
                            }
                            match target {
                                RebindTarget::Up => cfg.scan_up = new_sc,
                                RebindTarget::Down => cfg.scan_down = new_sc,
                                RebindTarget::Left => cfg.scan_left = new_sc,
                                RebindTarget::Right => cfg.scan_right = new_sc,
                                _ => {}
                            }
                            save_config(cfg);
                            PostMessageW(MAIN_HWND, WM_REBIND_DONE, 0, 0);
                            return 1;
                        }
                    }
                }

                let hotkey_vk = HOTKEY_VK.load(Ordering::Relaxed);
                if kb.vkCode == hotkey_vk {
                    if is_down {
                        if !HOTKEY_HELD.swap(true, Ordering::Relaxed) && !MAIN_HWND.is_null() {
                            PostMessageW(MAIN_HWND, WM_TOGGLE_HOOK, 0, 0);
                        }
                    } else {
                        HOTKEY_HELD.store(false, Ordering::Relaxed);
                    }
                } else {
                    let is_extended = (kb.flags & LLKHF_EXTENDED) != 0;
                    match decide_hook_action(kb.vkCode, kb.scanCode, is_extended, is_up, kb.time) {
                        HookAction::Pass => {}
                        HookAction::Suppress => return 1,
                        HookAction::SendArrow { vk, scan, is_up } => {
                            send_arrow_async(vk, scan, is_up);
                            return 1;
                        }
                    }
                }
            }
        }
    }

    CallNextHookEx(HOOK_HANDLE, code, wparam, lparam)
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_TRAYICON => {
            let ev = lparam as u32;
            if ev == WM_LBUTTONUP {
                let was_enabled = ENABLED.load(Ordering::Relaxed);
                toggle_enabled_fn();
                if !was_enabled {
                    show_panel();
                }
            } else if ev == WM_RBUTTONUP {
                show_context_menu(hwnd);
            }
            0
        }
        WM_TOGGLE_HOOK => {
            toggle_enabled_fn();
            0
        }
        WM_REBIND_DONE => {
            clear_rebind();
            0
        }
        WM_DRIVER_KEYS_UPDATED => {
            if REBINDING.load(Ordering::Relaxed) {
                clear_rebind();
            }
            refresh_panel();
            let cfg = get_config_copy();
            let t = tr(resolve_lang(&cfg.language));
            let cap = wide("Numpad Arrow");
            let msg = wide(t.driver_keys_msg);
            if MessageBoxW(hwnd, msg.as_ptr(), cap.as_ptr(), MB_YESNO | MB_ICONQUESTION) == IDYES {
                restart_windows_now();
            }
            0
        }
        WM_SHOW_PANEL => {
            if !update_tray(NIM_MODIFY) {
                let _ = update_tray(NIM_ADD);
            }
            show_panel();
            0
        }
        WM_TIMER => {
            if wparam == 1 && update_tray(NIM_ADD) {
                KillTimer(hwnd, 1);
            } else if wparam == 2
                && ENABLED.load(Ordering::Relaxed)
                && HELD_ARROWS.load(Ordering::Relaxed) == 0
                && !REBINDING.load(Ordering::Relaxed)
            {
                let now = GetTickCount();
                let last = LAST_HOOK_TICK.load(Ordering::Relaxed);
                if now.wrapping_sub(last) > 12_000 {
                    request_reinstall_hook();
                    LAST_HOOK_TICK.store(now, Ordering::Relaxed);
                }
            }
            0
        }
        WM_POWERBROADCAST => {
            if wparam == PBT_APMRESUMEAUTOMATIC || wparam == PBT_APMRESUMESUSPEND {
                request_reinstall_hook();
            }
            1
        }
        WM_UPDATE_RESULT => {
            if let Ok(mut g) = PENDING_UPDATE.lock() {
                if let Some((silent_if_ok, release_opt, status_msg)) = g.take() {
                    let t = tr(resolve_lang(&get_config_copy().language));
                    set_update_status(status_msg.clone());
                    if let Some(info) = release_opt {
                        let text = wide(&format!(
                            "{} ({} / v{})",
                            t.update_prompt_body,
                            info.version,
                            env!("CARGO_PKG_VERSION")
                        ));
                        let title = wide(t.update_prompt_title);
                        if MessageBoxW(hwnd, text.as_ptr(), title.as_ptr(), MB_YESNO | MB_ICONINFORMATION)
                            == IDYES
                        {
                            start_auto_update(info);
                        }
                    } else if !silent_if_ok {
                        let text = wide(&status_msg);
                        let title = wide(t.update_prompt_title);
                        MessageBoxW(hwnd, text.as_ptr(), title.as_ptr(), MB_OK | MB_ICONINFORMATION);
                    }
                }
            }
            0
        }
        WM_UPDATE_PROGRESS => {
            let t = tr(resolve_lang(&get_config_copy().language));
            set_update_status(format!("{} {}%", t.updating_dl, wparam));
            0
        }
        WM_UPDATE_DOWNLOAD_DONE => {
            if let Ok(mut g) = PENDING_DL_RESULT.lock() {
                if let Some((outcome, fallback_html_url)) = g.take() {
                    let t = tr(resolve_lang(&get_config_copy().language));
                    match outcome {
                        Ok(temp_exe_path) => {
                            let install_dir = std::env::current_exe()
                                .ok()
                                .and_then(|p| p.parent().map(|d| d.display().to_string()))
                                .unwrap_or_default();
                            let op = wide("runas");
                            let file = wide(&temp_exe_path);
                            let params = wide(&format!("/update \"{}\"", install_dir));
                            let launched = ShellExecuteW(
                                null_mut(),
                                op.as_ptr(),
                                file.as_ptr(),
                                params.as_ptr(),
                                null(),
                                1,
                            ) as isize;
                            if launched > 32 {
                                PostQuitMessage(0);
                            } else {
                                set_update_status(t.update_dl_err.to_string());
                            }
                        }
                        Err(err) => {
                            set_update_status(err.clone());
                            let text = wide(&format!("{}\n\n({})", t.update_dl_err, err));
                            let title = wide(t.update_prompt_title);
                            if MessageBoxW(hwnd, text.as_ptr(), title.as_ptr(), MB_YESNO | MB_ICONERROR)
                                == IDYES
                            {
                                let op = wide("open");
                                let u = wide(&fallback_html_url);
                                ShellExecuteW(null_mut(), op.as_ptr(), u.as_ptr(), null(), null(), 1);
                            }
                        }
                    }
                }
            }
            0
        }
        WM_COMMAND => {
            let cmd = wparam & 0xFFFF;
            match cmd {
                IDM_PANEL => show_panel(),
                IDM_TOGGLE => toggle_enabled_fn(),
                IDM_PRESET_8546 => {
                    let mut cfg = get_config_copy();
                    cfg.scan_up = 0x48;
                    cfg.scan_down = 0x4C;
                    cfg.scan_left = 0x4B;
                    cfg.scan_right = 0x4D;
                    save_config(cfg);
                    refresh_panel();
                }
                IDM_PRESET_8246 => {
                    let mut cfg = get_config_copy();
                    cfg.scan_up = 0x48;
                    cfg.scan_down = 0x50;
                    cfg.scan_left = 0x4B;
                    cfg.scan_right = 0x4D;
                    save_config(cfg);
                    refresh_panel();
                }
                IDM_LOCK_OTHERS => {
                    let mut cfg = get_config_copy();
                    cfg.lock_other_numpad = !cfg.lock_other_numpad;
                    save_config(cfg);
                    refresh_panel();
                }
                IDM_STARTUP => {
                    toggle_startup();
                    refresh_panel();
                }
                IDM_CHECK_UPDATE => trigger_update_check(false),
                IDM_EXIT => PostQuitMessage(0),
                _ => {}
            }
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => {
            if TASKBAR_CREATED_MSG != 0 && msg == TASKBAR_CREATED_MSG {
                if !update_tray(NIM_ADD) {
                    SetTimer(MAIN_HWND, 1, 1500, None);
                }
                return 0;
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
    }
}

#[link(name = "user32")]
extern "system" {
    fn SetProcessDpiAwarenessContext(value: isize) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetTickCount() -> u32;
}

fn main() {
    unsafe {
        // DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2 = -4
        let _ = SetProcessDpiAwarenessContext(-4);
        let mutex_name = wide("Global\\numpad2arrow_single_instance_v1");
        let _mutex = CreateMutexW(null(), 1, mutex_name.as_ptr());
        let err = GetLastError();
        if _mutex.is_null() || err == ERROR_ALREADY_EXISTS || err == ERROR_ACCESS_DENIED {
            let cls = wide("numpad2arrow_tray_wnd");
            let existing = FindWindowW(cls.as_ptr(), null());
            if !existing.is_null() {
                PostMessageW(existing, WM_SHOW_PANEL, 0, 0);
            }
            return;
        }

        enable_dark_context_menu();
        STARTUP_CACHED.store(query_startup_task(), Ordering::Relaxed);
        DRIVER_CACHED.store(load_boot_driver_map(), Ordering::Relaxed);

        let cfg = AppConfig::load();
        let is_autostart = std::env::args().any(|a| a.eq_ignore_ascii_case("--autostart"));
        let show_on_start = !is_autostart
            || cfg.show_panel_on_start
            || std::env::args().any(|a| a.eq_ignore_ascii_case("--show-panel"));
        let auto_upd = cfg.auto_check_update;
        let auto_nl = cfg.auto_numlock_off;
        save_config(cfg);

        let hinstance = GetModuleHandleW(null());
        ICON_ON = load_small_icon_from_ico(ICON_ON_BYTES);
        ICON_OFF = load_small_icon_from_ico(ICON_OFF_BYTES);

        let class_name = wide("numpad2arrow_tray_wnd");
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: ICON_ON,
            hCursor: null_mut(),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: class_name.as_ptr(),
            hIconSm: ICON_ON,
        };
        RegisterClassExW(&wc);

        MAIN_HWND = CreateWindowExW(
            0,
            class_name.as_ptr(),
            class_name.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            hinstance,
            null(),
        );
        let tb_msg = wide("TaskbarCreated");
        TASKBAR_CREATED_MSG = RegisterWindowMessageW(tb_msg.as_ptr());
        ChangeWindowMessageFilterEx(MAIN_HWND, WM_SHOW_PANEL, MSGFLT_ALLOW, null_mut());

        init_panel(
            hinstance,
            ICON_ON,
            PanelCallbacks {
                is_enabled: || ENABLED.load(Ordering::Relaxed),
                on_toggle_enabled: toggle_enabled_fn,
                get_config: get_config_copy,
                on_update_config: |c| {
                    let nl = c.auto_numlock_off;
                    save_config(c);
                    if nl && ENABLED.load(Ordering::Relaxed) {
                        ensure_numlock_off();
                    }
                    update_tray(NIM_MODIFY);
                    refresh_panel();
                },
                is_startup: is_startup_enabled,
                on_toggle_startup: toggle_startup,
                is_driver_mode: is_driver_mode_enabled,
                is_driver_pending_reboot,
                on_toggle_driver_mode: toggle_driver_mode,
                on_check_update: || trigger_update_check(false),
                on_rebind_changed: |target| {
                    REBINDING.store(target != RebindTarget::None, Ordering::Relaxed);
                },
                on_open_website: || {
                    let op = wide("open");
                    let u = wide("https://huyvu2512.io.vn/");
                    ShellExecuteW(null_mut(), op.as_ptr(), u.as_ptr(), null(), null(), 1);
                },
                on_open_app_site: || {
                    let op = wide("open");
                    let u = wide("https://numpad.huyvu2512.io.vn/");
                    ShellExecuteW(null_mut(), op.as_ptr(), u.as_ptr(), null(), null(), 1);
                },
                on_open_github: || {
                    let repo = get_config_copy().github_repo;
                    let op = wide("open");
                    let u = wide(&format!("https://github.com/{repo}"));
                    ShellExecuteW(null_mut(), op.as_ptr(), u.as_ptr(), null(), null(), 1);
                },
                on_open_report: || {
                    report::show_report_dialog(get_config_copy());
                },
            },
        );

        if !update_tray(NIM_ADD) {
            SetTimer(MAIN_HWND, 1, 1500, None);
        }
        if auto_nl {
            ensure_numlock_off();
        }
        if show_on_start {
            show_panel();
        }
        if auto_upd {
            trigger_update_check(true);
        }

        spawn_sender_thread();
        if !spawn_hook_thread(hinstance) {
            let t = tr(resolve_lang(&get_config_copy().language));
            let msg = wide(t.hook_err);
            let title = wide("Numpad Arrow");
            MessageBoxW(null_mut(), msg.as_ptr(), title.as_ptr(), MB_OK | MB_ICONERROR);
            return;
        }
        LAST_HOOK_TICK.store(GetTickCount(), Ordering::Relaxed);
        SetTimer(MAIN_HWND, 2, 15_000, None);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        release_held_arrows();
        let htid = HOOK_TID.load(Ordering::Acquire);
        if htid != 0 {
            PostThreadMessageW(htid, WM_QUIT, 0, 0);
        }
        let stid = SENDER_TID.load(Ordering::Acquire);
        if stid != 0 {
            PostThreadMessageW(stid, WM_QUIT, 0, 0);
        }
        let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
        nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = MAIN_HWND;
        nid.uID = 1;
        Shell_NotifyIconW(NIM_DELETE, &nid);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn test_multi_key_diagonal_and_wasd_zero_drop() {
        ENABLED.store(true, Ordering::Relaxed);
        HELD_ARROWS.store(0, Ordering::Relaxed);
        for slot in &LAST_ARROW_TICK {
            slot.store(0, Ordering::Relaxed);
        }
        sync_hook_atomics(&AppConfig::default());

        // Hold Numpad 5 (Down) + Numpad 6 (Right) simultaneously
        assert_eq!(
            decide_hook_action(0x0C, 0x4C, false, false, 1000),
            HookAction::SendArrow { vk: VK_DOWN, scan: 0x50, is_up: false }
        );
        assert_eq!(
            decide_hook_action(0x27, 0x4D, false, false, 1010),
            HookAction::SendArrow { vk: VK_RIGHT, scan: 0x4D, is_up: false }
        );

        // Rapid auto-repeat (< 250ms) while holding 2 movement keys is suppressed (no SendInput flood)
        assert_eq!(decide_hook_action(0x27, 0x4D, false, false, 1043), HookAction::Suppress);
        assert_eq!(decide_hook_action(0x0C, 0x4C, false, false, 1043), HookAction::Suppress);

        // Press Z, D, S, W, A, E, Q, C, Shift while holding 5+6 -> ALL must Pass immediately
        let game_keys: &[(u32, u32)] = &[
            (0x5A, 0x2C), // Z
            (0x44, 0x20), // D
            (0x53, 0x1F), // S
            (0x57, 0x11), // W
            (0x41, 0x1E), // A
            (0x45, 0x12), // E
            (0x51, 0x10), // Q
            (0x43, 0x2E), // C
            (0xA0, 0x2A), // LShift
        ];
        for &(vk, sc) in game_keys {
            assert_eq!(decide_hook_action(vk, sc, false, false, 1050), HookAction::Pass);
            assert_eq!(decide_hook_action(vk, sc, false, true, 1060), HookAction::Pass);
        }

        // Missed KEYUP recovery: fresh press > 250ms later is never dropped
        assert_eq!(
            decide_hook_action(0x0C, 0x4C, false, false, 2000),
            HookAction::SendArrow { vk: VK_DOWN, scan: 0x50, is_up: false }
        );

        // Release both movement keys -> exact KEYUP sent and HELD_ARROWS cleared
        assert_eq!(
            decide_hook_action(0x27, 0x4D, false, true, 2050),
            HookAction::SendArrow { vk: VK_RIGHT, scan: 0x4D, is_up: true }
        );
        assert_eq!(
            decide_hook_action(0x0C, 0x4C, false, true, 2060),
            HookAction::SendArrow { vk: VK_DOWN, scan: 0x50, is_up: true }
        );
        assert_eq!(HELD_ARROWS.load(Ordering::Relaxed), 0);

        // Scancode Map binary hex generation & reverse-parse check (8-5-4-6 and 8-2-4-6)
        let hex_8546 = build_scancode_map_hex(0x48, 0x4C, 0x4B, 0x4D);
        assert_eq!(
            hex_8546,
            "00000000000000000500000048e0480050e04c004be04b004de04d0000000000"
        );
        assert_eq!(parse_scancode_map_hex(&hex_8546), [0x48, 0x4C, 0x4B, 0x4D]);
        assert_eq!(
            parse_scancode_map_hex("00000000000000000500000048E0480050E050004BE04B004DE04D0000000000"),
            [0x48, 0x50, 0x4B, 0x4D]
        );

        // Latency benchmark: 100,000 events must finish in well under 50ms
        let start = Instant::now();
        for i in 0..100_000u32 {
            let (vk, sc) = game_keys[(i as usize) % game_keys.len()];
            assert_eq!(decide_hook_action(vk, sc, false, (i & 1) != 0, 3000 + i), HookAction::Pass);
        }
        let elapsed = start.elapsed();
        assert!(elapsed.as_millis() < 50, "Hook path too slow: {:?}", elapsed);
    }
}
