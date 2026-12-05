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
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

use windows_sys::Win32::Foundation::{
    GetLastError, ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS, HWND, LPARAM, LRESULT, POINT, WPARAM,
};
use windows_sys::Win32::Graphics::Gdi::{
    CreateDIBSection, DeleteObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP,
};
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
use windows_sys::Win32::System::Threading::CreateMutexW;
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
    GetCursorPos, GetMessageW, GetSystemMetrics, KillTimer, MessageBoxW, PostMessageW,
    PostQuitMessage, RegisterClassExW, RegisterWindowMessageW, SetForegroundWindow,
    SetMenuItemBitmaps, SetTimer, SetWindowsHookExW, TrackPopupMenu, TranslateMessage,
    UnhookWindowsHookEx, HICON, HMENU, IDYES, KBDLLHOOKSTRUCT, LR_DEFAULTCOLOR, MB_ICONERROR,
    MB_ICONINFORMATION, MB_OK, MB_YESNO, MF_BYCOMMAND, MF_CHECKED, MF_SEPARATOR, MF_STRING,
    MF_UNCHECKED, MSG, MSGFLT_ALLOW, SM_CXSMICON, TPM_BOTTOMALIGN, TPM_LEFTALIGN, WH_KEYBOARD_LL,
    WM_APP, WM_COMMAND, WM_DESTROY, WM_KEYDOWN, WM_KEYUP, WM_LBUTTONUP, WM_RBUTTONUP,
    WM_SYSKEYDOWN, WM_SYSKEYUP, WM_TIMER, WNDCLASSEXW,
};

use config::{is_valid_numpad_non_extended, AppConfig};
use i18n::{resolve_lang, tr};
use ui::{
    clear_rebind, current_rebind, init_panel, refresh_panel, set_update_status, show_panel,
    PanelCallbacks, RebindTarget,
};
use updater::{check_github_release, UpdateCheckResult};

const WM_TRAYICON: u32 = WM_APP + 1;
const WM_TOGGLE_HOOK: u32 = WM_APP + 2;
const WM_REBIND_DONE: u32 = WM_APP + 3;
const WM_UPDATE_RESULT: u32 = WM_APP + 4;
const WM_SHOW_PANEL: u32 = WM_APP + 5;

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
static REBINDING: AtomicBool = AtomicBool::new(false);
static CONFIG: Mutex<Option<AppConfig>> = Mutex::new(None);
static PENDING_UPDATE: Mutex<Option<(bool, Option<(String, String)>, String)>> = Mutex::new(None);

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

fn save_config(cfg: AppConfig) {
    cfg.save();
    if let Ok(mut g) = CONFIG.lock() {
        *g = Some(cfg);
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

fn trigger_update_check(silent_if_ok: bool) {
    let cfg = get_config_copy();
    let t = tr(resolve_lang(&cfg.language));
    let repo = cfg.github_repo;
    if !silent_if_ok {
        set_update_status(t.checking_upd.to_string());
    }
    std::thread::spawn(move || {
        let res = check_github_release(&repo, env!("CARGO_PKG_VERSION"));
        let payload = match res {
            UpdateCheckResult::UpdateAvailable(info) => (
                silent_if_ok,
                Some((info.version.clone(), info.html_url)),
                format!("{}: {}", t.update_found_short, info.version),
            ),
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

fn toggle_enabled_fn() {
    unsafe {
        let next = !ENABLED.load(Ordering::Relaxed);
        ENABLED.store(next, Ordering::Relaxed);
        if next && get_config_copy().auto_numlock_off {
            ensure_numlock_off();
        }
        update_tray(NIM_MODIFY);
        refresh_panel();
    }
}

unsafe fn make_menu_icon(kind: u8) -> HBITMAP {
    let mut bmi: BITMAPINFO = std::mem::zeroed();
    bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    bmi.bmiHeader.biWidth = 16;
    bmi.bmiHeader.biHeight = -16; // top-down
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;

    let mut bits: *mut core::ffi::c_void = null_mut();
    let hbmp = CreateDIBSection(null_mut(), &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
    if hbmp.is_null() || bits.is_null() {
        return null_mut();
    }

    let px = std::slice::from_raw_parts_mut(bits as *mut u32, 16 * 16);
    px.fill(0);
    let white: u32 = 0xFFE8_EAED;
    let mut plot = |x: i32, y: i32| {
        if (0..16).contains(&x) && (0..16).contains(&y) {
            px[(y * 16 + x) as usize] = white;
        }
    };

    match kind {
        0 => {
            // Dashboard/Panel icon (grid box)
            for i in 2..=13 {
                plot(i, 2);
                plot(i, 13);
                plot(2, i);
                plot(13, i);
                plot(7, i);
            }
            for i in 7..=13 {
                plot(i, 7);
            }
        }
        1 => {
            // Refresh / Update circular arrow icon
            for i in 4..=11 {
                plot(i, 3);
                plot(i, 12);
            }
            for i in 5..=10 {
                plot(3, i);
                plot(12, i);
            }
            plot(10, 2);
            plot(11, 3);
            plot(10, 4);
            plot(5, 11);
            plot(4, 12);
            plot(5, 13);
        }
        2 => {
            // Exit X icon
            for i in 3..=12 {
                plot(i, i);
                plot(15 - i, i);
            }
        }
        _ => {}
    }

    hbmp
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

unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let msg = wparam as u32;
        let is_down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
        let is_up = msg == WM_KEYUP || msg == WM_SYSKEYUP;

        if is_down || is_up {
            let kb = &*(lparam as *const KBDLLHOOKSTRUCT);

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
                    } else if !is_extended && is_valid_numpad_non_extended(kb.scanCode) {
                        let mut cfg = get_config_copy();
                        match target {
                            RebindTarget::Up => cfg.scan_up = kb.scanCode,
                            RebindTarget::Down => cfg.scan_down = kb.scanCode,
                            RebindTarget::Left => cfg.scan_left = kb.scanCode,
                            RebindTarget::Right => cfg.scan_right = kb.scanCode,
                            _ => {}
                        }
                        save_config(cfg);
                        PostMessageW(MAIN_HWND, WM_REBIND_DONE, 0, 0);
                        return 1;
                    }
                }

                let cfg = get_config_copy();
                if kb.vkCode == cfg.hotkey_vk && is_down {
                    if !MAIN_HWND.is_null() {
                        PostMessageW(MAIN_HWND, WM_TOGGLE_HOOK, 0, 0);
                    }
                } else if ENABLED.load(Ordering::Relaxed) {
                    let is_extended = (kb.flags & LLKHF_EXTENDED) != 0;

                    if !is_extended {
                        let mapped = if kb.scanCode == cfg.scan_up {
                            Some((VK_UP, 0x48))
                        } else if kb.scanCode == cfg.scan_down {
                            Some((VK_DOWN, 0x50))
                        } else if kb.scanCode == cfg.scan_left {
                            Some((VK_LEFT, 0x4B))
                        } else if kb.scanCode == cfg.scan_right {
                            Some((VK_RIGHT, 0x4D))
                        } else {
                            None
                        };

                        if let Some((vk, scan)) = mapped {
                            send_arrow_key(vk, scan, is_up);
                            return 1;
                        }

                        if cfg.lock_other_numpad && is_valid_numpad_non_extended(kb.scanCode) {
                            return 1;
                        }
                    } else if cfg.lock_other_numpad && kb.scanCode == 0x1C {
                        return 1;
                    }

                    if cfg.lock_other_numpad
                        && (kb.vkCode == VK_DIVIDE as u32 || kb.vkCode == VK_NUMLOCK as u32)
                    {
                        return 1;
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
            }
            0
        }
        WM_UPDATE_RESULT => {
            if let Ok(mut g) = PENDING_UPDATE.lock() {
                if let Some((silent_if_ok, release_opt, status_msg)) = g.take() {
                    let t = tr(resolve_lang(&get_config_copy().language));
                    set_update_status(status_msg.clone());
                    if let Some((ver, url)) = release_opt {
                        let text = wide(&format!(
                            "{} ({} / v{})",
                            t.update_prompt_body,
                            ver,
                            env!("CARGO_PKG_VERSION")
                        ));
                        let title = wide(t.update_prompt_title);
                        if MessageBoxW(hwnd, text.as_ptr(), title.as_ptr(), MB_YESNO | MB_ICONINFORMATION)
                            == IDYES
                        {
                            let op = wide("open");
                            let u = wide(&url);
                            ShellExecuteW(null_mut(), op.as_ptr(), u.as_ptr(), null(), null(), 1);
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
                    save_config(c);
                    unsafe { update_tray(NIM_MODIFY); }
                    refresh_panel();
                },
                is_startup: is_startup_enabled,
                on_toggle_startup: toggle_startup,
                on_check_update: || trigger_update_check(false),
                on_rebind_changed: |target| {
                    REBINDING.store(target != RebindTarget::None, Ordering::Relaxed);
                },
                on_open_website: || {
                    let op = wide("open");
                    let u = wide("https://huyvu2512.io.vn/");
                    unsafe {
                        ShellExecuteW(null_mut(), op.as_ptr(), u.as_ptr(), null(), null(), 1);
                    }
                },
                on_open_app_site: || {
                    let op = wide("open");
                    let u = wide("https://numpad.huyvu2512.io.vn/");
                    unsafe {
                        ShellExecuteW(null_mut(), op.as_ptr(), u.as_ptr(), null(), null(), 1);
                    }
                },
                on_open_github: || {
                    let repo = get_config_copy().github_repo;
                    let op = wide("open");
                    let u = wide(&format!("https://github.com/{repo}"));
                    unsafe {
                        ShellExecuteW(null_mut(), op.as_ptr(), u.as_ptr(), null(), null(), 1);
                    }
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

        HOOK_HANDLE = SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), hinstance, 0);
        if HOOK_HANDLE.is_null() {
            let t = tr(resolve_lang(&get_config_copy().language));
            let msg = wide(t.hook_err);
            let title = wide("Numpad Arrow");
            MessageBoxW(null_mut(), msg.as_ptr(), title.as_ptr(), MB_OK | MB_ICONERROR);
            return;
        }

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        UnhookWindowsHookEx(HOOK_HANDLE);
        let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
        nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = MAIN_HWND;
        nid.uID = 1;
        Shell_NotifyIconW(NIM_DELETE, &nid);
    }
}
