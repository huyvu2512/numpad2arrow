use std::mem::size_of;
use std::ptr::{null, null_mut};
use std::sync::Mutex;

use windows_sys::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows_sys::Win32::Graphics::Gdi::{
    CreateFontW, CreateSolidBrush, DeleteObject, SetBkColor, SetTextColor, HBRUSH, HDC, HFONT,
};
use windows_sys::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders,
    WinHttpReceiveResponse, WinHttpSendRequest, WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
    WINHTTP_FLAG_SECURE, WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AdjustWindowRectEx, CreateWindowExW, DefWindowProcW, DestroyWindow, GetSystemMetrics,
    GetWindowTextW, LoadCursorW, RegisterClassExW, SendMessageW, SetForegroundWindow, SetWindowPos,
    ShowWindow, BS_PUSHBUTTON, ES_AUTOHSCROLL, ES_AUTOVSCROLL, ES_MULTILINE, IDC_ARROW,
    MB_ICONINFORMATION, MB_OK, SM_CXSCREEN, SM_CYSCREEN, SW_SHOW, SWP_NOZORDER, WM_CLOSE,
    WM_COMMAND, WM_CTLCOLORBTN, WM_CTLCOLOREDIT, WM_CTLCOLORSTATIC, WM_DESTROY, WM_SETFONT,
    WNDCLASSEXW, WS_BORDER, WS_CAPTION, WS_CHILD, WS_OVERLAPPED, WS_SYSMENU, WS_TABSTOP,
    WS_VISIBLE, WS_VSCROLL,
};

use crate::config::AppConfig;
use crate::i18n::{resolve_lang, tr};

const ID_ED_TITLE: usize = 201;
const ID_ED_BODY: usize = 202;
const ID_ED_CONTACT: usize = 203;
const ID_BTN_SEND: usize = 204;
const ID_BTN_CLOSE: usize = 205;

static mut RPT_HWND: HWND = null_mut();
static mut ED_TITLE: HWND = null_mut();
static mut ED_BODY: HWND = null_mut();
static mut ED_CONTACT: HWND = null_mut();
static mut BR_BG: HBRUSH = null_mut();
static mut BR_EDIT: HBRUSH = null_mut();
static mut FONT_UI: HFONT = null_mut();
static RPT_CFG: Mutex<Option<AppConfig>> = Mutex::new(None);

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

fn get_edit_text(hwnd: HWND) -> String {
    let mut buf = [0u16; 2048];
    let len = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
    if len <= 0 {
        String::new()
    } else {
        String::from_utf16_lossy(&buf[..len as usize]).trim().to_string()
    }
}

fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        match *b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char);
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn json_escape(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => {}
            _ => out.push(ch),
        }
    }
    out
}

fn post_webhook(url: &str, title: &str, body: &str) -> bool {
    let clean = url.strip_prefix("https://").unwrap_or(url);
    let Some((host, path)) = clean.split_once('/') else {
        return false;
    };
    let path = format!("/{path}");
    let payload = format!(
        "{{\"title\":\"{}\",\"body\":\"{}\"}}",
        json_escape(title),
        json_escape(body)
    );
    unsafe {
        let ua = wide("NumpadArrow-Report/1.0");
        let hs = WinHttpOpen(ua.as_ptr(), WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, null(), null(), 0);
        if hs.is_null() {
            return false;
        }
        let hw = wide(host);
        let hc = WinHttpConnect(hs, hw.as_ptr(), 443, 0);
        if hc.is_null() {
            WinHttpCloseHandle(hs);
            return false;
        }
        let m = wide("POST");
        let pw = wide(&path);
        let hr = WinHttpOpenRequest(hc, m.as_ptr(), pw.as_ptr(), null(), null(), null(), WINHTTP_FLAG_SECURE);
        if hr.is_null() {
            WinHttpCloseHandle(hc);
            WinHttpCloseHandle(hs);
            return false;
        }
        let hdr = wide("Content-Type: application/json\r\n");
        let bytes = payload.as_bytes();
        let mut ok = WinHttpSendRequest(
            hr,
            hdr.as_ptr(),
            u32::MAX,
            bytes.as_ptr() as *mut _,
            bytes.len() as u32,
            bytes.len() as u32,
            0,
        ) != 0
            && WinHttpReceiveResponse(hr, null_mut()) != 0;
        if ok {
            let mut status: u32 = 0;
            let mut status_len: u32 = size_of::<u32>() as u32;
            let _ = WinHttpQueryHeaders(
                hr,
                WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                null(),
                &mut status as *mut _ as *mut _,
                &mut status_len,
                null_mut(),
            );
            ok = (200..300).contains(&status);
        }
        WinHttpCloseHandle(hr);
        WinHttpCloseHandle(hc);
        WinHttpCloseHandle(hs);
        ok
    }
}

pub fn show_report_dialog(cfg: AppConfig) {
    if let Ok(mut g) = RPT_CFG.lock() {
        *g = Some(cfg.clone());
    }
    unsafe {
        if !RPT_HWND.is_null() {
            ShowWindow(RPT_HWND, SW_SHOW);
            SetForegroundWindow(RPT_HWND);
            return;
        }

        let hinst = GetModuleHandleW(null());
        if BR_BG.is_null() {
            BR_BG = CreateSolidBrush(rgb(24, 24, 27));
            BR_EDIT = CreateSolidBrush(rgb(36, 36, 42));
        }

        let cls = wide("numpad2arrow_report_wnd");
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(report_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: null_mut(),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: BR_BG,
            lpszMenuName: null(),
            lpszClassName: cls.as_ptr(),
            hIconSm: null_mut(),
        };
        RegisterClassExW(&wc);

        let t = tr(resolve_lang(&cfg.language));
        let title_w = wide(t.dlg_report_title);
        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU;
        RPT_HWND = CreateWindowExW(
            0,
            cls.as_ptr(),
            title_w.as_ptr(),
            style,
            0,
            0,
            460,
            390,
            null_mut(),
            null_mut(),
            hinst,
            null(),
        );

        let dark: i32 = 1;
        let _ = DwmSetWindowAttribute(RPT_HWND, 20, &dark as *const _ as *const _, 4);
        let corner: i32 = 2;
        let _ = DwmSetWindowAttribute(RPT_HWND, 33, &corner as *const _ as *const _, 4);

        let dpi = GetDpiForWindow(RPT_HWND).max(96) as i32;
        let s = |v: i32| v * dpi / 96;
        let mut rc = RECT { left: 0, top: 0, right: s(440), bottom: s(370) };
        AdjustWindowRectEx(&mut rc, style, 0, 0);
        let w = rc.right - rc.left;
        let h = rc.bottom - rc.top;
        let x = (GetSystemMetrics(SM_CXSCREEN) - w) / 2;
        let y = (GetSystemMetrics(SM_CYSCREEN) - h) / 2;
        SetWindowPos(RPT_HWND, null_mut(), x, y, w, h, SWP_NOZORDER);

        let face = wide("Segoe UI");
        FONT_UI = CreateFontW(-s(13), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr());

        let static_cls = wide("STATIC");
        let edit_cls = wide("EDIT");
        let btn_cls = wide("BUTTON");

        let add_lbl = |txt: &str, lx: i32, ly: i32, lw: i32| {
            let tw = wide(txt);
            let hw = CreateWindowExW(
                0,
                static_cls.as_ptr(),
                tw.as_ptr(),
                WS_CHILD | WS_VISIBLE,
                s(lx),
                s(ly),
                s(lw),
                s(20),
                RPT_HWND,
                null_mut(),
                hinst,
                null(),
            );
            SendMessageW(hw, WM_SETFONT, FONT_UI as WPARAM, 1);
        };

        add_lbl(t.dlg_subject, 20, 16, 400);
        ED_TITLE = CreateWindowExW(
            0,
            edit_cls.as_ptr(),
            null(),
            WS_CHILD | WS_VISIBLE | WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL as u32,
            s(20),
            s(40),
            s(400),
            s(28),
            RPT_HWND,
            ID_ED_TITLE as _,
            hinst,
            null(),
        );
        SendMessageW(ED_TITLE, WM_SETFONT, FONT_UI as WPARAM, 1);

        add_lbl(t.dlg_desc, 20, 80, 400);
        ED_BODY = CreateWindowExW(
            0,
            edit_cls.as_ptr(),
            null(),
            WS_CHILD
                | WS_VISIBLE
                | WS_BORDER
                | WS_TABSTOP
                | WS_VSCROLL
                | ES_MULTILINE as u32
                | ES_AUTOVSCROLL as u32,
            s(20),
            s(104),
            s(400),
            s(124),
            RPT_HWND,
            ID_ED_BODY as _,
            hinst,
            null(),
        );
        SendMessageW(ED_BODY, WM_SETFONT, FONT_UI as WPARAM, 1);

        add_lbl(t.dlg_contact, 20, 240, 400);
        ED_CONTACT = CreateWindowExW(
            0,
            edit_cls.as_ptr(),
            null(),
            WS_CHILD | WS_VISIBLE | WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL as u32,
            s(20),
            s(264),
            s(400),
            s(28),
            RPT_HWND,
            ID_ED_CONTACT as _,
            hinst,
            null(),
        );
        SendMessageW(ED_CONTACT, WM_SETFONT, FONT_UI as WPARAM, 1);

        let send_w = wide(t.dlg_send);
        let b_send = CreateWindowExW(
            0,
            btn_cls.as_ptr(),
            send_w.as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON as u32,
            s(210),
            s(314),
            s(110),
            s(34),
            RPT_HWND,
            ID_BTN_SEND as _,
            hinst,
            null(),
        );
        SendMessageW(b_send, WM_SETFONT, FONT_UI as WPARAM, 1);

        let close_w = wide(t.dlg_close);
        let b_close = CreateWindowExW(
            0,
            btn_cls.as_ptr(),
            close_w.as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON as u32,
            s(330),
            s(314),
            s(90),
            s(34),
            RPT_HWND,
            ID_BTN_CLOSE as _,
            hinst,
            null(),
        );
        SendMessageW(b_close, WM_SETFONT, FONT_UI as WPARAM, 1);

        ShowWindow(RPT_HWND, SW_SHOW);
        SetForegroundWindow(RPT_HWND);
    }
}

unsafe extern "system" fn report_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_CTLCOLORSTATIC => {
            let hdc = wparam as HDC;
            SetTextColor(hdc, rgb(228, 228, 231));
            SetBkColor(hdc, rgb(24, 24, 27));
            BR_BG as LRESULT
        }
        WM_CTLCOLOREDIT => {
            let hdc = wparam as HDC;
            SetTextColor(hdc, rgb(244, 244, 245));
            SetBkColor(hdc, rgb(36, 36, 42));
            BR_EDIT as LRESULT
        }
        WM_CTLCOLORBTN => {
            let hdc = wparam as HDC;
            SetTextColor(hdc, rgb(244, 244, 245));
            SetBkColor(hdc, rgb(42, 42, 48));
            BR_EDIT as LRESULT
        }
        WM_COMMAND => {
            let id = wparam & 0xFFFF;
            if id == ID_BTN_CLOSE {
                DestroyWindow(hwnd);
            } else if id == ID_BTN_SEND {
                let cfg = RPT_CFG.lock().ok().and_then(|g| g.clone()).unwrap_or_default();
                let t = tr(resolve_lang(&cfg.language));
                let title = get_edit_text(ED_TITLE);
                let body = get_edit_text(ED_BODY);
                let contact = get_edit_text(ED_CONTACT);
                if title.is_empty() && body.is_empty() {
                    let msg_w = wide(t.dlg_empty_err);
                    let cap_w = wide("Numpad Arrow");
                    windows_sys::Win32::UI::WindowsAndMessaging::MessageBoxW(
                        hwnd,
                        msg_w.as_ptr(),
                        cap_w.as_ptr(),
                        MB_OK | MB_ICONINFORMATION,
                    );
                    return 0;
                }
                let final_title = if title.is_empty() {
                    "User Feedback".to_string()
                } else {
                    title
                };
                let full_body = format!(
                    "{}\n\n---\nContact: {}\nApp: Numpad Arrow v{}",
                    body,
                    if contact.is_empty() { "Anonymous" } else { &contact },
                    env!("CARGO_PKG_VERSION")
                );

                DestroyWindow(hwnd);
                std::thread::spawn(move || {
                    let t = tr(resolve_lang(&cfg.language));
                    if !cfg.report_webhook.is_empty()
                        && post_webhook(&cfg.report_webhook, &final_title, &full_body)
                    {
                        let ok_msg = wide(t.dlg_sent_ok);
                        let ok_title = wide("Numpad Arrow");
                        unsafe {
                            windows_sys::Win32::UI::WindowsAndMessaging::MessageBoxW(
                                null_mut(),
                                ok_msg.as_ptr(),
                                ok_title.as_ptr(),
                                MB_OK | MB_ICONINFORMATION,
                            );
                        }
                    } else {
                        let url = format!(
                            "https://github.com/{}/issues/new?title={}&body={}",
                            cfg.github_repo,
                            url_encode(&final_title),
                            url_encode(&full_body)
                        );
                        let op = wide("open");
                        let u = wide(&url);
                        unsafe {
                            ShellExecuteW(null_mut(), op.as_ptr(), u.as_ptr(), null(), null(), 1);
                        }
                    }
                });
            }
            0
        }
        WM_CLOSE => {
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            RPT_HWND = null_mut();
            if !FONT_UI.is_null() {
                DeleteObject(FONT_UI);
                FONT_UI = null_mut();
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
