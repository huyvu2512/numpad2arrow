use std::mem::size_of;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, ClientToScreen, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW,
    DeleteDC, DeleteObject, DrawTextW, EndPaint, InvalidateRect, SelectObject, SetBkMode,
    SetTextColor, DT_CENTER, DT_LEFT, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, HDC, HFONT,
    PAINTSTRUCT, SRCCOPY, TRANSPARENT,
};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, AdjustWindowRectEx, BringWindowToTop, CreatePopupMenu, CreateWindowExW,
    DestroyMenu, GetClientRect, GetSystemMetrics, KillTimer, LoadCursorW, MessageBoxW,
    RegisterClassExW, SetForegroundWindow, SetTimer, SetWindowPos, ShowWindow, TrackPopupMenu,
    IDC_ARROW, IDYES, MB_ICONQUESTION, MB_YESNO, MF_CHECKED, MF_STRING, MF_UNCHECKED, SM_CXSCREEN,
    SM_CYSCREEN, SW_HIDE, SW_RESTORE, SWP_NOZORDER, TPM_LEFTALIGN, TPM_RETURNCMD, TPM_TOPALIGN,
    WM_ACTIVATE, WM_CLOSE, WM_DESTROY, WM_ERASEBKGND, WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_PAINT,
    WM_RBUTTONDOWN, WM_TIMER, WNDCLASSEXW, WS_CAPTION, WS_MINIMIZEBOX, WS_OVERLAPPED, WS_SYSMENU,
};

#[repr(C)]
struct GdiplusStartupInput {
    gdiplus_version: u32,
    debug_event_callback: usize,
    suppress_background_thread: i32,
    suppress_external_codecs: i32,
}

struct GdipApi {
    create_from_hdc: unsafe extern "system" fn(HDC, *mut usize) -> i32,
    delete_graphics: unsafe extern "system" fn(usize) -> i32,
    set_smoothing: unsafe extern "system" fn(usize, i32) -> i32,
    graphics_clear: unsafe extern "system" fn(usize, u32) -> i32,
    create_solid_fill: unsafe extern "system" fn(u32, *mut usize) -> i32,
    delete_brush: unsafe extern "system" fn(usize) -> i32,
    create_pen1: unsafe extern "system" fn(u32, f32, i32, *mut usize) -> i32,
    delete_pen: unsafe extern "system" fn(usize) -> i32,
    set_pen_cap: unsafe extern "system" fn(usize, i32, i32, i32) -> i32,
    draw_line: unsafe extern "system" fn(usize, usize, f32, f32, f32, f32) -> i32,
    draw_arc: unsafe extern "system" fn(usize, usize, f32, f32, f32, f32, f32, f32) -> i32,
    fill_ellipse: unsafe extern "system" fn(usize, usize, f32, f32, f32, f32) -> i32,
    create_path: unsafe extern "system" fn(i32, *mut usize) -> i32,
    delete_path: unsafe extern "system" fn(usize) -> i32,
    add_path_arc: unsafe extern "system" fn(usize, f32, f32, f32, f32, f32, f32) -> i32,
    close_path_figure: unsafe extern "system" fn(usize) -> i32,
    fill_path: unsafe extern "system" fn(usize, usize, usize) -> i32,
    draw_path: unsafe extern "system" fn(usize, usize, usize) -> i32,
}

static mut GDIP: Option<GdipApi> = None;

unsafe fn load_gdip() {
    let dll = wide("gdiplus.dll");
    let h = LoadLibraryW(dll.as_ptr());
    if h.is_null() {
        return;
    }
    macro_rules! proc {
        ($name:literal) => {
            match GetProcAddress(h, concat!($name, "\0").as_ptr()) {
                Some(p) => std::mem::transmute(p),
                None => return,
            }
        };
    }
    let startup: unsafe extern "system" fn(*mut usize, *const GdiplusStartupInput, usize) -> i32 =
        proc!("GdiplusStartup");
    let mut token: usize = 0;
    let si = GdiplusStartupInput {
        gdiplus_version: 1,
        debug_event_callback: 0,
        suppress_background_thread: 0,
        suppress_external_codecs: 0,
    };
    let _ = startup(&mut token, &si, 0);

    GDIP = Some(GdipApi {
        create_from_hdc: proc!("GdipCreateFromHDC"),
        delete_graphics: proc!("GdipDeleteGraphics"),
        set_smoothing: proc!("GdipSetSmoothingMode"),
        graphics_clear: proc!("GdipGraphicsClear"),
        create_solid_fill: proc!("GdipCreateSolidFill"),
        delete_brush: proc!("GdipDeleteBrush"),
        create_pen1: proc!("GdipCreatePen1"),
        delete_pen: proc!("GdipDeletePen"),
        set_pen_cap: proc!("GdipSetPenLineCap197819"),
        draw_line: proc!("GdipDrawLine"),
        draw_arc: proc!("GdipDrawArc"),
        fill_ellipse: proc!("GdipFillEllipse"),
        create_path: proc!("GdipCreatePath"),
        delete_path: proc!("GdipDeletePath"),
        add_path_arc: proc!("GdipAddPathArc"),
        close_path_figure: proc!("GdipClosePathFigure"),
        fill_path: proc!("GdipFillPath"),
        draw_path: proc!("GdipDrawPath"),
    });
}

use crate::config::{numpad_scan_name, vk_name, AppConfig};
use crate::i18n::{lang_display_name, resolve_lang, tr};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RebindTarget {
    None,
    Up,
    Down,
    Left,
    Right,
    Hotkey,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Keys,
    Settings,
    About,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum HitTarget {
    MasterSwitch,
    TabKeys,
    TabSettings,
    TabAbout,
    BindUp,
    BindDown,
    BindLeft,
    BindRight,
    Preset5213,
    Preset8246,
    Preset8546,
    BindHotkey,
    ToggleLockOthers,
    ToggleAutoNumlock,
    ToggleStartup,
    ToggleShowOnStart,
    CycleLanguage,
    ToggleAutoUpdate,
    CheckUpdateNow,
    ResetDefaults,
    OpenWebsite,
    OpenAppSite,
    OpenReport,
    OpenGithub,
}

pub struct PanelCallbacks {
    pub is_enabled: fn() -> bool,
    pub on_toggle_enabled: fn(),
    pub get_config: fn() -> AppConfig,
    pub on_update_config: fn(AppConfig),
    pub is_startup: fn() -> bool,
    pub on_toggle_startup: fn(),
    pub on_check_update: fn(),
    pub on_rebind_changed: fn(RebindTarget),
    pub on_open_website: fn(),
    pub on_open_app_site: fn(),
    pub on_open_github: fn(),
    pub on_open_report: fn(),
}

static mut PANEL_HWND: HWND = null_mut();
static mut ACTIVE_TAB: Tab = Tab::Keys;
static mut REBIND_TARGET: RebindTarget = RebindTarget::None;
static mut UPDATE_STATUS: Option<String> = None;
static mut HITS: Vec<(RECT, HitTarget)> = Vec::new();
static mut HOVER_TARGET: Option<HitTarget> = None;
static mut CALLBACKS: Option<PanelCallbacks> = None;
static mut PAINT_GP: usize = 0;
static mut BACK_DC: HDC = null_mut();
static mut BACK_BMP: windows_sys::Win32::Graphics::Gdi::HBITMAP = null_mut();
static mut BACK_W: i32 = 0;
static mut BACK_H: i32 = 0;
static mut ANIM_POS: [f32; 6] = [0.0; 6];
static mut ANIM_TARGET: [f32; 6] = [0.0; 6];
static mut ANIM_INIT: bool = false;
static mut LANG_BTN_RECT: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };

#[inline]
unsafe fn gdip() -> Option<&'static GdipApi> {
    (*(&raw const GDIP)).as_ref()
}

#[inline]
unsafe fn callbacks() -> Option<&'static PanelCallbacks> {
    (*(&raw const CALLBACKS)).as_ref()
}

#[inline]
unsafe fn hits() -> &'static [(RECT, HitTarget)] {
    (*(&raw const HITS)).as_slice()
}

#[inline]
unsafe fn hits_mut() -> &'static mut Vec<(RECT, HitTarget)> {
    &mut *(&raw mut HITS)
}

#[inline]
unsafe fn update_status() -> Option<&'static str> {
    (*(&raw const UPDATE_STATUS)).as_deref()
}

fn colorref_to_argb(c: COLORREF) -> u32 {
    0xFF00_0000 | ((c & 0xFF) << 16) | (c & 0xFF00) | ((c >> 16) & 0xFF)
}

fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn init_panel(hinstance: *mut core::ffi::c_void, icon: *mut core::ffi::c_void, cb: PanelCallbacks) {
    unsafe {
        CALLBACKS = Some(cb);
        let cls = wide("numpad2arrow_panel_wnd");
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(panel_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: icon,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: cls.as_ptr(),
            hIconSm: icon,
        };
        RegisterClassExW(&wc);

        let title = wide("Numpad Arrow");
        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
        PANEL_HWND = CreateWindowExW(
            0,
            cls.as_ptr(),
            title.as_ptr(),
            style,
            240,
            140,
            560,
            600,
            null_mut(),
            null_mut(),
            hinstance,
            null(),
        );

        load_gdip();

        let dark_mode: i32 = 1;
        let _ = DwmSetWindowAttribute(PANEL_HWND, 20, &dark_mode as *const _ as *const _, 4);
        let corner: i32 = 2; // DWMWCP_ROUND
        let _ = DwmSetWindowAttribute(PANEL_HWND, 33, &corner as *const _ as *const _, 4);

        let dpi = GetDpiForWindow(PANEL_HWND).max(96) as i32;
        let mut rc = RECT {
            left: 0,
            top: 0,
            right: 540 * dpi / 96,
            bottom: 552 * dpi / 96,
        };
        AdjustWindowRectEx(&mut rc, style, 0, 0);
        let win_w = rc.right - rc.left;
        let win_h = rc.bottom - rc.top;
        let x = (GetSystemMetrics(SM_CXSCREEN) - win_w) / 2;
        let y = (GetSystemMetrics(SM_CYSCREEN) - win_h) / 2;
        SetWindowPos(PANEL_HWND, null_mut(), x, y, win_w, win_h, SWP_NOZORDER);
    }
}

pub fn show_panel() {
    unsafe {
        if !PANEL_HWND.is_null() {
            ShowWindow(PANEL_HWND, SW_RESTORE);
            BringWindowToTop(PANEL_HWND);
            windows_sys::Win32::UI::WindowsAndMessaging::SetForegroundWindow(PANEL_HWND);
            InvalidateRect(PANEL_HWND, null(), 0);
        }
    }
}

pub fn refresh_panel() {
    unsafe {
        if !PANEL_HWND.is_null() {
            SetTimer(PANEL_HWND, 1, 16, None);
            InvalidateRect(PANEL_HWND, null(), 0);
        }
    }
}

pub fn set_update_status(text: String) {
    unsafe {
        UPDATE_STATUS = Some(text);
        refresh_panel();
    }
}

pub fn current_rebind() -> RebindTarget {
    unsafe { REBIND_TARGET }
}

pub fn clear_rebind() {
    unsafe {
        REBIND_TARGET = RebindTarget::None;
        if let Some(cb) = callbacks() {
            (cb.on_rebind_changed)(RebindTarget::None);
        }
        refresh_panel();
    }
}

unsafe fn make_font(pt_px: i32, bold: bool) -> HFONT {
    let face = wide("Segoe UI");
    CreateFontW(
        -pt_px,
        0,
        0,
        0,
        if bold { 600 } else { 400 },
        0,
        0,
        0,
        1,
        0,
        0,
        5, // CLEARTYPE_QUALITY
        0,
        face.as_ptr(),
    )
}

unsafe fn fill_round_rect(_hdc: HDC, r: RECT, radius: i32, fill: COLORREF, border: Option<COLORREF>) {
    let gp = PAINT_GP;
    let Some(g) = gdip() else { return; };
    if gp == 0 {
        return;
    }
    let x = r.left as f32;
    let y = r.top as f32;
    let w = (r.right - r.left) as f32;
    let h = (r.bottom - r.top) as f32;
    let d = (radius as f32).min(w).min(h);

    let mut path: usize = 0;
    (g.create_path)(0, &mut path);
    (g.add_path_arc)(path, x, y, d, d, 180.0, 90.0);
    (g.add_path_arc)(path, x + w - d, y, d, d, 270.0, 90.0);
    (g.add_path_arc)(path, x + w - d, y + h - d, d, d, 0.0, 90.0);
    (g.add_path_arc)(path, x, y + h - d, d, d, 90.0, 90.0);
    (g.close_path_figure)(path);

    let mut br: usize = 0;
    (g.create_solid_fill)(colorref_to_argb(fill), &mut br);
    (g.fill_path)(gp, br, path);
    (g.delete_brush)(br);

    if let Some(bc) = border {
        let mut pen: usize = 0;
        (g.create_pen1)(colorref_to_argb(bc), 1.0, 2, &mut pen);
        (g.draw_path)(gp, pen, path);
        (g.delete_pen)(pen);
    }

    (g.delete_path)(path);
}

unsafe fn draw_text(hdc: HDC, r: RECT, text: &str, font: HFONT, color: COLORREF, center: bool) {
    let old_f = SelectObject(hdc, font);
    SetTextColor(hdc, color);
    let mut w = wide(text);
    let mut rc = r;
    let flags = DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | if center { DT_CENTER } else { DT_LEFT };
    DrawTextW(hdc, w.as_mut_ptr(), -1, &mut rc, flags);
    SelectObject(hdc, old_f);
}

pub unsafe fn render_menu_icon(kind: u8) -> windows_sys::Win32::Graphics::Gdi::HBITMAP {
    use windows_sys::Win32::Graphics::Gdi::{
        CreateDIBSection, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
    };
    let mut bmi: BITMAPINFO = std::mem::zeroed();
    bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    bmi.bmiHeader.biWidth = 16;
    bmi.bmiHeader.biHeight = -16;
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;

    let mut bits: *mut core::ffi::c_void = null_mut();
    let hbmp = CreateDIBSection(null_mut(), &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
    if hbmp.is_null() || bits.is_null() {
        return null_mut();
    }
    let Some(g) = gdip() else {
        return hbmp;
    };

    let dc = CreateCompatibleDC(null_mut());
    let old = SelectObject(dc, hbmp);
    let mut gp: usize = 0;
    (g.create_from_hdc)(dc, &mut gp);
    if gp != 0 {
        (g.set_smoothing)(gp, 4);
        (g.graphics_clear)(gp, 0x0000_0000);
        let mut pen: usize = 0;
        (g.create_pen1)(0xFFE4_E4E7, 1.4, 2, &mut pen);
        (g.set_pen_cap)(pen, 2, 2, 0); // LineCapRound

        match kind {
            0 => {
                // Clean rounded dashboard icon
                let mut path: usize = 0;
                (g.create_path)(0, &mut path);
                (g.add_path_arc)(path, 2.0, 2.0, 3.0, 3.0, 180.0, 90.0);
                (g.add_path_arc)(path, 10.0, 2.0, 3.0, 3.0, 270.0, 90.0);
                (g.add_path_arc)(path, 10.0, 10.0, 3.0, 3.0, 0.0, 90.0);
                (g.add_path_arc)(path, 2.0, 10.0, 3.0, 3.0, 90.0, 90.0);
                (g.close_path_figure)(path);
                (g.draw_path)(gp, pen, path);
                (g.delete_path)(path);
                (g.draw_line)(gp, pen, 7.0, 2.5, 7.0, 12.5);
                (g.draw_line)(gp, pen, 7.0, 7.5, 12.5, 7.5);
            }
            1 => {
                // Smooth circular refresh/update arc + arrow
                (g.draw_arc)(gp, pen, 2.5, 2.5, 10.0, 10.0, 20.0, 290.0);
                (g.draw_line)(gp, pen, 10.5, 2.5, 12.5, 4.5);
                (g.draw_line)(gp, pen, 12.5, 4.5, 9.8, 5.2);
            }
            2 => {
                // Smooth X exit icon
                (g.draw_line)(gp, pen, 3.5, 3.5, 11.5, 11.5);
                (g.draw_line)(gp, pen, 11.5, 3.5, 3.5, 11.5);
            }
            _ => {}
        }

        (g.delete_pen)(pen);
        (g.delete_graphics)(gp);
    }
    SelectObject(dc, old);
    DeleteDC(dc);
    hbmp
}

unsafe fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    ((a as f32) + ((b as f32) - (a as f32)) * t).round().clamp(0.0, 255.0) as u8
}

unsafe fn draw_switch(hdc: HDC, x: i32, y: i32, sc: f32, pos: f32) -> RECT {
    let sw = (40.0 * sc) as i32;
    let sh = (22.0 * sc) as i32;
    let rc = RECT {
        left: x,
        top: y,
        right: x + sw,
        bottom: y + sh,
    };
    let tr_r = lerp_u8(46, 228, pos);
    let tr_g = lerp_u8(46, 228, pos);
    let tr_b = lerp_u8(52, 231, pos);
    fill_round_rect(hdc, rc, sh, rgb(tr_r, tr_g, tr_b), None);

    let pad = 3.0 * sc;
    let d = (sh as f32) - pad * 2.0;
    let travel = (sw as f32) - pad * 2.0 - d;
    let kx = (rc.left as f32) + pad + travel * pos;
    let ky = (rc.top as f32) + pad;
    if let Some(g) = gdip() {
        if PAINT_GP != 0 {
            let kr = lerp_u8(159, 24, pos);
            let kg = lerp_u8(159, 24, pos);
            let kb = lerp_u8(168, 27, pos);
            let knob = 0xFF00_0000 | ((kr as u32) << 16) | ((kg as u32) << 8) | (kb as u32);
            let mut br: usize = 0;
            (g.create_solid_fill)(knob, &mut br);
            (g.fill_ellipse)(PAINT_GP, br, kx, ky, d, d);
            (g.delete_brush)(br);
        }
    }
    rc
}

unsafe fn draw_chevron_down(rc: RECT, sc: f32) {
    if let Some(g) = gdip() {
        if PAINT_GP != 0 {
            let mut pen: usize = 0;
            (g.create_pen1)(0xFFA1_A1AA, 1.5 * sc, 2, &mut pen);
            (g.set_pen_cap)(pen, 2, 2, 0);
            let cx = (rc.right as f32) - 16.0 * sc;
            let cy = ((rc.top + rc.bottom) as f32) * 0.5 + 1.0 * sc;
            let arm = 3.6 * sc;
            (g.draw_line)(gp_val(), pen, cx - arm, cy - arm * 0.6, cx, cy + arm * 0.5);
            (g.draw_line)(gp_val(), pen, cx, cy + arm * 0.5, cx + arm, cy - arm * 0.6);
            (g.delete_pen)(pen);
        }
    }
}

unsafe fn gp_val() -> usize {
    PAINT_GP
}

unsafe fn paint_panel(hwnd: HWND) {
    let mut ps: PAINTSTRUCT = std::mem::zeroed();
    let hdc_win = BeginPaint(hwnd, &mut ps);
    let mut client: RECT = std::mem::zeroed();
    GetClientRect(hwnd, &mut client);
    let cw = (client.right - client.left).max(1);
    let ch = (client.bottom - client.top).max(1);

    if BACK_DC.is_null() || BACK_W != cw || BACK_H != ch {
        if !BACK_BMP.is_null() {
            DeleteObject(BACK_BMP);
        }
        if !BACK_DC.is_null() {
            DeleteDC(BACK_DC);
        }
        BACK_DC = CreateCompatibleDC(hdc_win);
        BACK_BMP = CreateCompatibleBitmap(hdc_win, cw, ch);
        SelectObject(BACK_DC, BACK_BMP);
        BACK_W = cw;
        BACK_H = ch;
    }
    let hdc = BACK_DC;
    SetBkMode(hdc, TRANSPARENT as i32);

    let dpi = GetDpiForWindow(hwnd).max(96) as f32;
    let sc = dpi / 96.0;
    let s = |v: i32| -> i32 { ((v as f32) * sc).round() as i32 };

    let bg_main = rgb(24, 24, 27);
    let bg_card = rgb(32, 32, 36);
    let border_card = rgb(46, 46, 52);
    let text_pri = rgb(244, 244, 245);
    let text_sec = rgb(161, 161, 170);
    let btn_bg = rgb(42, 42, 48);
    let btn_hover = rgb(54, 54, 62);
    let accent = rgb(63, 63, 70);

    if let Some(g) = gdip() {
        (g.create_from_hdc)(hdc, &raw mut PAINT_GP);
        if PAINT_GP != 0 {
            (g.set_smoothing)(PAINT_GP, 4);
            (g.graphics_clear)(PAINT_GP, 0xFF18_181B);
        }
    }

    let f_title = make_font(s(17), true);
    let f_heading = make_font(s(15), true);
    let f_sub = make_font(s(12), false);
    let f_sec = make_font(s(13), false);
    let f_body = make_font(s(13), false);
    let white = rgb(255, 255, 255);

    let mut texts: Vec<(RECT, String, HFONT, COLORREF, bool)> = Vec::new();
    let mut queue_text = |r: RECT, t: &str, f: HFONT, c: COLORREF, center: bool| {
        texts.push((r, t.to_string(), f, c, center));
    };

    hits_mut().clear();
    let Some(cb) = callbacks() else {
        if PAINT_GP != 0 {
            if let Some(g) = gdip() {
                (g.delete_graphics)(PAINT_GP);
            }
            PAINT_GP = 0;
        }
        EndPaint(hwnd, &ps);
        return;
    };
    let enabled = (cb.is_enabled)();
    let cfg = (cb.get_config)();
    let startup = (cb.is_startup)();
    let lang = resolve_lang(&cfg.language);
    let t = tr(lang);

    let targets = [
        if enabled { 1.0 } else { 0.0 },
        if cfg.lock_other_numpad { 1.0 } else { 0.0 },
        if cfg.auto_numlock_off { 1.0 } else { 0.0 },
        if startup { 1.0 } else { 0.0 },
        if cfg.show_panel_on_start { 1.0 } else { 0.0 },
        if cfg.auto_check_update { 1.0 } else { 0.0 },
    ];
    let btn_fill = |target: HitTarget| -> COLORREF {
        if HOVER_TARGET == Some(target) {
            btn_hover
        } else {
            btn_bg
        }
    };
    ANIM_TARGET = targets;
    if !ANIM_INIT {
        ANIM_POS = targets;
        ANIM_INIT = true;
    }

    let pad = s(22);

    // Header
    queue_text(
        RECT { left: pad, top: s(18), right: cw - s(160), bottom: s(44) },
        "Numpad Arrow",
        f_title,
        white,
        false,
    );
    queue_text(
        RECT { left: pad, top: s(44), right: cw - s(160), bottom: s(64) },
        &format!(
            "v{}  •  {}",
            env!("CARGO_PKG_VERSION"),
            if enabled { t.status_on } else { t.status_off }
        ),
        f_sub,
        text_sec,
        false,
    );

    let sw_rc = draw_switch(hdc, cw - pad - s(40), s(28), sc, ANIM_POS[0]);
    hits_mut().push((sw_rc, HitTarget::MasterSwitch));

    // Tabs (3 clean monochrome tabs)
    let tab_y = s(76);
    let tab_h = s(32);
    let tab1_rc = RECT { left: pad, top: tab_y, right: pad + s(150), bottom: tab_y + tab_h };
    let tab2_rc = RECT { left: pad + s(158), top: tab_y, right: pad + s(272), bottom: tab_y + tab_h };
    let tab3_rc = RECT { left: pad + s(280), top: tab_y, right: pad + s(398), bottom: tab_y + tab_h };
    fill_round_rect(
        hdc,
        tab1_rc,
        s(8),
        if ACTIVE_TAB == Tab::Keys { btn_bg } else { bg_main },
        if ACTIVE_TAB == Tab::Keys { Some(border_card) } else { None },
    );
    fill_round_rect(
        hdc,
        tab2_rc,
        s(8),
        if ACTIVE_TAB == Tab::Settings { btn_bg } else { bg_main },
        if ACTIVE_TAB == Tab::Settings { Some(border_card) } else { None },
    );
    fill_round_rect(
        hdc,
        tab3_rc,
        s(8),
        if ACTIVE_TAB == Tab::About { btn_bg } else { bg_main },
        if ACTIVE_TAB == Tab::About { Some(border_card) } else { None },
    );
    queue_text(
        tab1_rc,
        t.tab_keys,
        f_sec,
        if ACTIVE_TAB == Tab::Keys { white } else { text_sec },
        true,
    );
    queue_text(
        tab2_rc,
        t.tab_settings,
        f_sec,
        if ACTIVE_TAB == Tab::Settings { white } else { text_sec },
        true,
    );
    queue_text(
        tab3_rc,
        t.tab_about,
        f_sec,
        if ACTIVE_TAB == Tab::About { white } else { text_sec },
        true,
    );
    hits_mut().push((tab1_rc, HitTarget::TabKeys));
    hits_mut().push((tab2_rc, HitTarget::TabSettings));
    hits_mut().push((tab3_rc, HitTarget::TabAbout));

    if ACTIVE_TAB == Tab::Keys {
        // Card 1: 4 key rows
        let c1 = RECT { left: pad, top: s(122), right: cw - pad, bottom: s(344) };
        fill_round_rect(hdc, c1, s(12), bg_card, Some(border_card));
        queue_text(
            RECT { left: pad + s(16), top: s(134), right: cw - pad - s(16), bottom: s(158) },
            t.sec_mapping,
            f_heading,
            white,
            false,
        );

        let rows = [
            (t.key_up, cfg.scan_up, RebindTarget::Up, HitTarget::BindUp),
            (t.key_down, cfg.scan_down, RebindTarget::Down, HitTarget::BindDown),
            (t.key_left, cfg.scan_left, RebindTarget::Left, HitTarget::BindLeft),
            (t.key_right, cfg.scan_right, RebindTarget::Right, HitTarget::BindRight),
        ];

        for (idx, (label, scan, rtarget, htarget)) in rows.iter().enumerate() {
            let ry = s(166) + (idx as i32) * s(42);
            queue_text(
                RECT { left: pad + s(16), top: ry, right: cw - pad - s(160), bottom: ry + s(32) },
                label,
                f_body,
                text_pri,
                false,
            );

            let btn_rc = RECT {
                left: cw - pad - s(144),
                top: ry,
                right: cw - pad - s(16),
                bottom: ry + s(32),
            };
            let is_rebinding = REBIND_TARGET == *rtarget;
            let bcol = if is_rebinding { accent } else { btn_fill(*htarget) };
            fill_round_rect(hdc, btn_rc, s(8), bcol, Some(border_card));
            let txt = if is_rebinding {
                t.press_key
            } else {
                numpad_scan_name(*scan)
            };
            queue_text(btn_rc, txt, f_sec, text_pri, true);
            hits_mut().push((btn_rc, *htarget));
        }

        // Card 2: Presets & Hotkey
        let c2 = RECT { left: pad, top: s(358), right: cw - pad, bottom: s(502) };
        fill_round_rect(hdc, c2, s(12), bg_card, Some(border_card));
        queue_text(
            RECT { left: pad + s(16), top: s(370), right: cw - pad - s(16), bottom: s(394) },
            t.sec_quick,
            f_heading,
            white,
            false,
        );

        queue_text(
            RECT { left: pad + s(16), top: s(404), right: pad + s(166), bottom: s(436) },
            t.presets,
            f_body,
            text_pri,
            false,
        );

        let is_5213 = cfg.scan_up == 0x4C
            && cfg.scan_down == 0x50
            && cfg.scan_left == 0x4F
            && cfg.scan_right == 0x51;
        let is_8246 = cfg.scan_up == 0x48
            && cfg.scan_down == 0x50
            && cfg.scan_left == 0x4B
            && cfg.scan_right == 0x4D;
        let is_8546 = cfg.scan_up == 0x48
            && cfg.scan_down == 0x4C
            && cfg.scan_left == 0x4B
            && cfg.scan_right == 0x4D;

        let p1 = RECT { left: cw - pad - s(314), top: s(404), right: cw - pad - s(220), bottom: s(436) };
        let p2 = RECT { left: cw - pad - s(212), top: s(404), right: cw - pad - s(118), bottom: s(436) };
        let p3 = RECT { left: cw - pad - s(110), top: s(404), right: cw - pad - s(16), bottom: s(436) };
        fill_round_rect(
            hdc,
            p1,
            s(8),
            if is_5213 { rgb(228, 228, 231) } else { btn_fill(HitTarget::Preset5213) },
            Some(if is_5213 { rgb(228, 228, 231) } else { border_card }),
        );
        fill_round_rect(
            hdc,
            p2,
            s(8),
            if is_8246 { rgb(228, 228, 231) } else { btn_fill(HitTarget::Preset8246) },
            Some(if is_8246 { rgb(228, 228, 231) } else { border_card }),
        );
        fill_round_rect(
            hdc,
            p3,
            s(8),
            if is_8546 { rgb(228, 228, 231) } else { btn_fill(HitTarget::Preset8546) },
            Some(if is_8546 { rgb(228, 228, 231) } else { border_card }),
        );
        queue_text(p1, "5 - 2 - 1 - 3", f_sec, if is_5213 { bg_main } else { text_pri }, true);
        queue_text(p2, "8 - 2 - 4 - 6", f_sec, if is_8246 { bg_main } else { text_pri }, true);
        queue_text(p3, "8 - 5 - 4 - 6", f_sec, if is_8546 { bg_main } else { text_pri }, true);
        hits_mut().push((p1, HitTarget::Preset5213));
        hits_mut().push((p2, HitTarget::Preset8246));
        hits_mut().push((p3, HitTarget::Preset8546));

        queue_text(
            RECT { left: pad + s(16), top: s(452), right: cw - pad - s(160), bottom: s(484) },
            t.hotkey,
            f_body,
            text_pri,
            false,
        );
        let hk_rc = RECT { left: cw - pad - s(144), top: s(452), right: cw - pad - s(16), bottom: s(484) };
        let hk_rebind = REBIND_TARGET == RebindTarget::Hotkey;
        fill_round_rect(
            hdc,
            hk_rc,
            s(8),
            if hk_rebind { accent } else { btn_fill(HitTarget::BindHotkey) },
            Some(border_card),
        );
        let hk_txt = if hk_rebind { t.press_key.to_string() } else { vk_name(cfg.hotkey_vk) };
        queue_text(hk_rc, &hk_txt, f_sec, text_pri, true);
        hits_mut().push((hk_rc, HitTarget::BindHotkey));

        let def_cfg = AppConfig::default();
        let keys_modified = cfg.scan_up != def_cfg.scan_up
            || cfg.scan_down != def_cfg.scan_down
            || cfg.scan_left != def_cfg.scan_left
            || cfg.scan_right != def_cfg.scan_right
            || cfg.hotkey_vk != def_cfg.hotkey_vk;

        let rst_btn = RECT { left: pad, top: s(514), right: pad + s(168), bottom: s(544) };
        fill_round_rect(
            hdc,
            rst_btn,
            s(8),
            if keys_modified { rgb(228, 228, 231) } else { btn_bg },
            Some(if keys_modified { rgb(255, 255, 255) } else { border_card }),
        );
        queue_text(
            rst_btn,
            t.reset_btn,
            f_sec,
            if keys_modified { bg_main } else { text_sec },
            true,
        );
        if keys_modified {
            hits_mut().push((rst_btn, HitTarget::ResetDefaults));
        }
    } else if ACTIVE_TAB == Tab::Settings {
        // Tab Settings (General card)
        let c1 = RECT { left: pad, top: s(122), right: cw - pad, bottom: s(378) };
        fill_round_rect(hdc, c1, s(12), bg_card, Some(border_card));
        queue_text(
            RECT { left: pad + s(16), top: s(134), right: cw - pad - s(16), bottom: s(158) },
            t.sec_general,
            f_heading,
            white,
            false,
        );

        let toggles = [
            (t.lock_others, 1usize, HitTarget::ToggleLockOthers),
            (t.auto_numlock, 2usize, HitTarget::ToggleAutoNumlock),
            (t.run_startup, 3usize, HitTarget::ToggleStartup),
            (t.show_on_start, 4usize, HitTarget::ToggleShowOnStart),
        ];

        for (idx, (label, anim_idx, htarget)) in toggles.iter().enumerate() {
            let ry = s(168) + (idx as i32) * s(40);
            queue_text(
                RECT { left: pad + s(16), top: ry, right: cw - pad - s(76), bottom: ry + s(28) },
                label,
                f_body,
                text_pri,
                false,
            );
            let s_rc = draw_switch(hdc, cw - pad - s(56), ry + s(3), sc, ANIM_POS[*anim_idx]);
            hits_mut().push((s_rc, *htarget));
        }

        // Language dropdown row
        let lang_y = s(332);
        queue_text(
            RECT { left: pad + s(16), top: lang_y, right: cw - pad - s(200), bottom: lang_y + s(32) },
            t.language_lbl,
            f_body,
            text_pri,
            false,
        );
        let lang_rc = RECT { left: cw - pad - s(188), top: lang_y, right: cw - pad - s(16), bottom: lang_y + s(32) };
        LANG_BTN_RECT = lang_rc;
        fill_round_rect(hdc, lang_rc, s(8), btn_fill(HitTarget::CycleLanguage), Some(border_card));
        draw_chevron_down(lang_rc, sc);
        queue_text(
            RECT { left: lang_rc.left + s(12), top: lang_rc.top, right: lang_rc.right - s(26), bottom: lang_rc.bottom },
            lang_display_name(&cfg.language, lang),
            f_sec,
            text_pri,
            false,
        );
        hits_mut().push((lang_rc, HitTarget::CycleLanguage));
    } else {
        // Tab About: Card 1 (Author, App Site, Report, GitHub) + Card 2 (Updates)
        let c1 = RECT { left: pad, top: s(122), right: cw - pad, bottom: s(370) };
        fill_round_rect(hdc, c1, s(12), bg_card, Some(border_card));
        queue_text(
            RECT { left: pad + s(16), top: s(134), right: cw - pad - s(16), bottom: s(158) },
            t.sec_info,
            f_heading,
            white,
            false,
        );

        let info_rows = [
            ("Huy Vũ", t.author_sub, t.btn_website, HitTarget::OpenWebsite),
            ("Numpad Arrow", "numpad.huyvu2512.io.vn", t.btn_website, HitTarget::OpenAppSite),
            (t.report_lbl, t.report_sub, t.btn_report, HitTarget::OpenReport),
            (t.github_lbl, t.github_sub, t.btn_github, HitTarget::OpenGithub),
        ];

        for (idx, (title_r, sub_r, btn_lbl, htarget)) in info_rows.iter().enumerate() {
            let ry = s(166) + (idx as i32) * s(50);
            queue_text(
                RECT { left: pad + s(16), top: ry, right: cw - pad - s(130), bottom: ry + s(19) },
                title_r,
                f_body,
                text_pri,
                false,
            );
            queue_text(
                RECT { left: pad + s(16), top: ry + s(19), right: cw - pad - s(130), bottom: ry + s(36) },
                sub_r,
                f_sub,
                text_sec,
                false,
            );
            let b_rc = RECT { left: cw - pad - s(112), top: ry + s(3), right: cw - pad - s(16), bottom: ry + s(33) };
            fill_round_rect(hdc, b_rc, s(8), btn_fill(*htarget), Some(border_card));
            queue_text(b_rc, btn_lbl, f_sec, text_pri, true);
            hits_mut().push((b_rc, *htarget));
        }

        // Card 2: Updates
        let c2 = RECT { left: pad, top: s(382), right: cw - pad, bottom: s(496) };
        fill_round_rect(hdc, c2, s(12), bg_card, Some(border_card));

        queue_text(
            RECT { left: pad + s(16), top: s(394), right: cw - pad - s(16), bottom: s(418) },
            t.updates_title,
            f_heading,
            white,
            false,
        );

        let default_ver = format!("{}: v{}", t.current_ver, env!("CARGO_PKG_VERSION"));
        let status_txt = update_status().unwrap_or(&default_ver);
        queue_text(
            RECT { left: pad + s(16), top: s(420), right: cw - pad - s(16), bottom: s(438) },
            status_txt,
            f_sub,
            text_sec,
            false,
        );

        queue_text(
            RECT { left: pad + s(16), top: s(448), right: cw - pad - s(220), bottom: s(480) },
            t.auto_update,
            f_body,
            text_pri,
            false,
        );
        let au_rc = draw_switch(hdc, cw - pad - s(222), s(453), sc, ANIM_POS[5]);
        hits_mut().push((au_rc, HitTarget::ToggleAutoUpdate));

        let upd_btn = RECT { left: cw - pad - s(166), top: s(448), right: cw - pad - s(16), bottom: s(480) };
        fill_round_rect(hdc, upd_btn, s(8), btn_fill(HitTarget::CheckUpdateNow), Some(border_card));
        queue_text(upd_btn, t.check_now, f_sec, text_pri, true);
        hits_mut().push((upd_btn, HitTarget::CheckUpdateNow));
    }

    if PAINT_GP != 0 {
        if let Some(g) = gdip() {
            (g.delete_graphics)(PAINT_GP);
        }
        PAINT_GP = 0;
    }

    for (r, txt, font, col, center) in texts {
        draw_text(hdc, r, &txt, font, col, center);
    }

    BitBlt(hdc_win, 0, 0, cw, ch, hdc, 0, 0, SRCCOPY);

    DeleteObject(f_title);
    DeleteObject(f_heading);
    DeleteObject(f_sub);
    DeleteObject(f_sec);
    DeleteObject(f_body);
    EndPaint(hwnd, &ps);
}

#[link(name = "kernel32")]
extern "system" {
    fn GetTickCount() -> u32;
}

static mut LANG_MENU_CLOSED_TICK: u32 = 0;

unsafe fn show_language_menu(hwnd: HWND, current: &str) -> Option<&'static str> {
    if GetTickCount().wrapping_sub(LANG_MENU_CLOSED_TICK) < 250 {
        return None;
    }
    let menu = CreatePopupMenu();
    let choices = [
        (1usize, "auto", lang_display_name("auto", resolve_lang("auto"))),
        (2usize, "vi", "Tiếng Việt"),
        (3usize, "en", "English"),
        (4usize, "ja", "日本語"),
        (5usize, "ko", "한국어"),
        (6usize, "zh", "中文"),
    ];
    for (id, code, label) in choices {
        let flags = MF_STRING | if current == code { MF_CHECKED } else { MF_UNCHECKED };
        let w = wide(label);
        AppendMenuW(menu, flags, id, w.as_ptr());
    }
    let mut pt = POINT {
        x: LANG_BTN_RECT.left,
        y: LANG_BTN_RECT.bottom + 2,
    };
    ClientToScreen(hwnd, &mut pt);
    SetForegroundWindow(hwnd);
    let cmd = TrackPopupMenu(
        menu,
        TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RETURNCMD,
        pt.x,
        pt.y,
        0,
        hwnd,
        null(),
    );
    DestroyMenu(menu);
    LANG_MENU_CLOSED_TICK = GetTickCount();
    choices
        .iter()
        .find(|(id, _, _)| *id == cmd as usize)
        .map(|(_, code, _)| *code)
}

unsafe extern "system" fn panel_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => 1,
        WM_TIMER => {
            if wparam == 1 {
                let mut moving = false;
                for i in 0..6 {
                    let diff = ANIM_TARGET[i] - ANIM_POS[i];
                    if diff.abs() > 0.02 {
                        ANIM_POS[i] += diff * 0.24;
                        moving = true;
                    } else {
                        ANIM_POS[i] = ANIM_TARGET[i];
                    }
                }
                InvalidateRect(hwnd, null(), 0);
                if !moving {
                    KillTimer(hwnd, 1);
                }
            }
            0
        }
        WM_PAINT => {
            paint_panel(hwnd);
            0
        }
        WM_MOUSEMOVE => {
            let pt = POINT {
                x: (lparam & 0xFFFF) as i16 as i32,
                y: ((lparam >> 16) & 0xFFFF) as i16 as i32,
            };
            let mut next_hover = None;
            for (rc, target) in hits().iter() {
                if pt.x >= rc.left && pt.x <= rc.right && pt.y >= rc.top && pt.y <= rc.bottom {
                    next_hover = Some(*target);
                    break;
                }
            }
            if next_hover != HOVER_TARGET {
                HOVER_TARGET = next_hover;
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_ACTIVATE => {
            if (wparam & 0xFFFF) == 0 && REBIND_TARGET != RebindTarget::None {
                REBIND_TARGET = RebindTarget::None;
                if let Some(cb) = callbacks() {
                    (cb.on_rebind_changed)(RebindTarget::None);
                }
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_RBUTTONDOWN => {
            if REBIND_TARGET != RebindTarget::None {
                REBIND_TARGET = RebindTarget::None;
                if let Some(cb) = callbacks() {
                    (cb.on_rebind_changed)(RebindTarget::None);
                }
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_LBUTTONDOWN => {
            if REBIND_TARGET != RebindTarget::None {
                REBIND_TARGET = RebindTarget::None;
                if let Some(cb) = callbacks() {
                    (cb.on_rebind_changed)(RebindTarget::None);
                }
                InvalidateRect(hwnd, null(), 0);
                return 0;
            }
            let pt = POINT {
                x: (lparam & 0xFFFF) as i16 as i32,
                y: ((lparam >> 16) & 0xFFFF) as i16 as i32,
            };
            let mut clicked = None;
            for (rc, target) in hits().iter() {
                if pt.x >= rc.left && pt.x <= rc.right && pt.y >= rc.top && pt.y <= rc.bottom {
                    clicked = Some(*target);
                    break;
                }
            }
            if let (Some(target), Some(cb)) = (clicked, callbacks()) {
                match target {
                    HitTarget::MasterSwitch => {
                        (cb.on_toggle_enabled)();
                        SetTimer(hwnd, 1, 16, None);
                    }
                    HitTarget::TabKeys => {
                        ACTIVE_TAB = Tab::Keys;
                        REBIND_TARGET = RebindTarget::None;
                        (cb.on_rebind_changed)(RebindTarget::None);
                    }
                    HitTarget::TabSettings => {
                        ACTIVE_TAB = Tab::Settings;
                        REBIND_TARGET = RebindTarget::None;
                        (cb.on_rebind_changed)(RebindTarget::None);
                    }
                    HitTarget::TabAbout => {
                        ACTIVE_TAB = Tab::About;
                        REBIND_TARGET = RebindTarget::None;
                        (cb.on_rebind_changed)(RebindTarget::None);
                    }
                    HitTarget::BindUp => {
                        REBIND_TARGET = RebindTarget::Up;
                        (cb.on_rebind_changed)(RebindTarget::Up);
                    }
                    HitTarget::BindDown => {
                        REBIND_TARGET = RebindTarget::Down;
                        (cb.on_rebind_changed)(RebindTarget::Down);
                    }
                    HitTarget::BindLeft => {
                        REBIND_TARGET = RebindTarget::Left;
                        (cb.on_rebind_changed)(RebindTarget::Left);
                    }
                    HitTarget::BindRight => {
                        REBIND_TARGET = RebindTarget::Right;
                        (cb.on_rebind_changed)(RebindTarget::Right);
                    }
                    HitTarget::BindHotkey => {
                        REBIND_TARGET = RebindTarget::Hotkey;
                        (cb.on_rebind_changed)(RebindTarget::Hotkey);
                    }
                    HitTarget::Preset5213 => {
                        let mut cfg = (cb.get_config)();
                        cfg.scan_up = 0x4C;
                        cfg.scan_down = 0x50;
                        cfg.scan_left = 0x4F;
                        cfg.scan_right = 0x51;
                        (cb.on_update_config)(cfg);
                    }
                    HitTarget::Preset8246 => {
                        let mut cfg = (cb.get_config)();
                        cfg.scan_up = 0x48;
                        cfg.scan_down = 0x50;
                        cfg.scan_left = 0x4B;
                        cfg.scan_right = 0x4D;
                        (cb.on_update_config)(cfg);
                    }
                    HitTarget::Preset8546 => {
                        let mut cfg = (cb.get_config)();
                        cfg.scan_up = 0x48;
                        cfg.scan_down = 0x4C;
                        cfg.scan_left = 0x4B;
                        cfg.scan_right = 0x4D;
                        (cb.on_update_config)(cfg);
                    }
                    HitTarget::ToggleLockOthers => {
                        let mut cfg = (cb.get_config)();
                        cfg.lock_other_numpad = !cfg.lock_other_numpad;
                        (cb.on_update_config)(cfg);
                        SetTimer(hwnd, 1, 16, None);
                    }
                    HitTarget::ToggleAutoNumlock => {
                        let mut cfg = (cb.get_config)();
                        cfg.auto_numlock_off = !cfg.auto_numlock_off;
                        (cb.on_update_config)(cfg);
                        SetTimer(hwnd, 1, 16, None);
                    }
                    HitTarget::ToggleStartup => {
                        (cb.on_toggle_startup)();
                        SetTimer(hwnd, 1, 16, None);
                    }
                    HitTarget::ToggleShowOnStart => {
                        let mut cfg = (cb.get_config)();
                        cfg.show_panel_on_start = !cfg.show_panel_on_start;
                        (cb.on_update_config)(cfg);
                        SetTimer(hwnd, 1, 16, None);
                    }
                    HitTarget::CycleLanguage => {
                        let mut cfg = (cb.get_config)();
                        if let Some(chosen) = show_language_menu(hwnd, &cfg.language) {
                            cfg.language = chosen.to_string();
                            (cb.on_update_config)(cfg);
                        }
                    }
                    HitTarget::ToggleAutoUpdate => {
                        let mut cfg = (cb.get_config)();
                        cfg.auto_check_update = !cfg.auto_check_update;
                        (cb.on_update_config)(cfg);
                        SetTimer(hwnd, 1, 16, None);
                    }
                    HitTarget::CheckUpdateNow => (cb.on_check_update)(),
                    HitTarget::ResetDefaults => {
                        let mut cfg = (cb.get_config)();
                        let t = tr(resolve_lang(&cfg.language));
                        let msg_w = wide(t.reset_confirm);
                        let cap_w = wide("Numpad Arrow");
                        if MessageBoxW(hwnd, msg_w.as_ptr(), cap_w.as_ptr(), MB_YESNO | MB_ICONQUESTION) == IDYES {
                            let def = AppConfig::default();
                            cfg.scan_up = def.scan_up;
                            cfg.scan_down = def.scan_down;
                            cfg.scan_left = def.scan_left;
                            cfg.scan_right = def.scan_right;
                            cfg.hotkey_vk = def.hotkey_vk;
                            (cb.on_update_config)(cfg);
                        }
                    }
                    HitTarget::OpenWebsite => (cb.on_open_website)(),
                    HitTarget::OpenAppSite => (cb.on_open_app_site)(),
                    HitTarget::OpenReport => (cb.on_open_report)(),
                    HitTarget::OpenGithub => (cb.on_open_github)(),
                }
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_CLOSE => {
            REBIND_TARGET = RebindTarget::None;
            if let Some(cb) = callbacks() {
                (cb.on_rebind_changed)(RebindTarget::None);
            }
            ShowWindow(hwnd, SW_HIDE);
            0
        }
        WM_DESTROY => 0,
        _ => windows_sys::Win32::UI::WindowsAndMessaging::DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
