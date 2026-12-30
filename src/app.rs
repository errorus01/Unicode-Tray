use std::ffi::c_void;
use std::mem::size_of;
use std::ptr::null;

use windows::core::{Error, PCWSTR};
use windows::Win32::Foundation::{
    CloseHandle, GetLastError, GlobalFree, HANDLE, HINSTANCE, HWND, LPARAM, LRESULT,
    POINT, RECT, WPARAM, ERROR_ALREADY_EXISTS,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, EndPaint, InvalidateRect, PAINTSTRUCT, ScreenToClient,
};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, RegisterHotKey, SetFocus, UnregisterHotKey,
    VK_DOWN, VK_END, VK_ESCAPE, VK_HOME, VK_LEFT, VK_RETURN, VK_RIGHT, VK_UP,
};
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
    Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIconFromResourceEx, CreatePopupMenu, CreateWindowExW, DefWindowProcW,
    DestroyIcon, DestroyMenu, DestroyWindow, DispatchMessageW, GetClientRect, GetCursorPos,
    GetMessageW, GetSystemMetrics, GetWindowLongPtrW, GetWindowRect, GetWindowTextW, KillTimer,
    LoadCursorW, MessageBoxW, MoveWindow, PostMessageW, PostQuitMessage,
    RegisterClassW, SendMessageW, SetForegroundWindow, SetTimer, SetWindowLongPtrW,
    SetWindowPos, SetWindowTextW, ShowWindow, TrackPopupMenu, TranslateMessage,
    CREATESTRUCTW, CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA, HTCAPTION,
    IDC_ARROW, MF_SEPARATOR, MF_STRING, MSG, SM_CXSCREEN, SM_CYSCREEN,
    SW_HIDE, SW_SHOW, TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_APP, WM_CHAR, WM_CLOSE,
    WM_COMMAND, WM_DESTROY, WM_ERASEBKGND, WM_EXITSIZEMOVE, WM_HOTKEY, WM_KEYDOWN, WM_KILLFOCUS,
    WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_NCDESTROY, WM_NCCREATE,
    WM_NCHITTEST, WM_NULL, WM_PAINT, WM_SETFOCUS, WM_SIZE, WM_TIMER,
    WNDCLASSW, WINDOW_EX_STYLE, WINDOW_STYLE, WS_CHILD, WS_EX_CLIENTEDGE, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_OVERLAPPEDWINDOW, WS_POPUP, WS_VISIBLE, WS_VSCROLL, WS_TABSTOP,
    ES_AUTOVSCROLL, ES_MULTILINE, ES_WANTRETURN, LR_DEFAULTCOLOR, SWP_SHOWWINDOW,
};

use crate::catalog::{self, CATEGORIES};
use crate::renderer::{Renderer, UiModel, WINDOW_HEIGHT, WINDOW_WIDTH};

const HOTKEY_ID: i32 = 0x554E;
const VK_U_CODE: u32 = 0x55;
const TRAY_ID: u32 = 1;
const TRAY_MESSAGE: u32 = WM_APP + 0x31;
const MENU_OPEN: usize = 1001;
const MENU_EXIT: usize = 1002;
const MENU_COMPOSE: usize = 1003;
const MENU_HIDE_TRAY: usize = 1004;
const CARET_TIMER_ID: usize = 0xCA01;
const CF_UNICODETEXT: u32 = 13;
const VISIBLE_ITEMS: usize = 40;
const GRID_COLUMNS: usize = 8;
const COMPOSER_WIDTH: i32 = 500;
const EM_REPLACESEL: u32 = 0x00C2;
const COMPOSER_HEIGHT: i32 = 340;
const COMPOSE_COPY_TEXT: &str = "Копировать";
const COMPOSE_CLEAR_TEXT: &str = "Очистить";

#[repr(align(4))]
struct AlignedIconBytes<const N: usize>([u8; N]);

static TRAY_ICON_BYTES: AlignedIconBytes<{ include_bytes!("../assets/tray-icon.png").len() }> =
    AlignedIconBytes(*include_bytes!("../assets/tray-icon.png"));

struct AppState {
    hwnd: HWND,
    instance: HINSTANCE,
    renderer: Option<Renderer>,
    tray_icon: windows::Win32::UI::WindowsAndMessaging::HICON,
    compose_hwnd: HWND,
    compose_edit: HWND,
    compose_copy: HWND,
    compose_clear: HWND,
    compose_status: HWND,
    compose_open: bool,
    last_position: Option<(i32, i32)>,
    query: Vec<u16>,
    caret_index: usize,
    search_focused: bool,
    caret_visible: bool,
    case_pair_sort: bool,
    category: &'static str,
    scroll: usize,
    selected: usize,
    hovered: Option<usize>,
    visible: bool,
    tray_added: bool,
    hide_tray_icon: bool,
    hotkey_registered: bool,
    render_error_shown: bool,
}

impl AppState {
    fn new() -> Self {
        Self {
            hwnd: HWND::default(),
            instance: HINSTANCE::default(),
            renderer: None,
            tray_icon: windows::Win32::UI::WindowsAndMessaging::HICON::default(),
            compose_hwnd: HWND::default(),
            compose_edit: HWND::default(),
            compose_copy: HWND::default(),
            compose_clear: HWND::default(),
            compose_status: HWND::default(),
            compose_open: false,
            last_position: None,
            query: Vec::new(),
            caret_index: 0,
            search_focused: false,
            caret_visible: false,
            case_pair_sort: false,
            category: "Все",
            scroll: 0,
            selected: 0,
            hovered: None,
            visible: false,
            tray_added: false,
            hide_tray_icon: false,
            hotkey_registered: false,
            render_error_shown: false,
        }
    }

    fn query_string(&self) -> String {
        String::from_utf16_lossy(&self.query)
    }

    fn results(&self) -> Vec<catalog::DisplaySymbol> {
        catalog::search_with_options(&self.query_string(), self.category, self.case_pair_sort)
    }

    fn invalidate(&self) {
        unsafe {
            let _ = InvalidateRect(Some(self.hwnd), None, false);
        }
    }
}

struct ComApartment(bool);

impl Drop for ComApartment {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize(); }
        }
    }
}

struct KernelHandle(HANDLE);

impl Drop for KernelHandle {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

pub fn run() -> windows::core::Result<()> {
    unsafe {
        let mutex_name = wide("Local\\UnicodeTray.Singleton");
        let mutex = CreateMutexW(None, false, PCWSTR(mutex_name.as_ptr()))?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let _ = CloseHandle(mutex);
            return Ok(());
        }
        let _mutex_guard = KernelHandle(mutex);

        // CoInitializeEx returns a raw HRESULT in windows 0.62.2.
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let _com_apartment = ComApartment(true);
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        let module = GetModuleHandleW(None)?;
        let instance = HINSTANCE(module.0);
        let class_name = wide("UnicodeTrayWindowClass");
        let cursor = LoadCursorW(None, IDC_ARROW)?;
        let window_class = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            hCursor: cursor,
            lpszClassName: PCWSTR(class_name.as_ptr()),
            ..Default::default()
        };
        if RegisterClassW(&window_class) == 0 {
            return Err(Error::from_thread());
        }

        let composer_class_name = wide("UnicodeTrayComposerWindowClass");
        let composer_class = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(composer_window_proc),
            hInstance: instance,
            hCursor: cursor,
            lpszClassName: PCWSTR(composer_class_name.as_ptr()),
            ..Default::default()
        };
        if RegisterClassW(&composer_class) == 0 {
            return Err(Error::from_thread());
        }

        let mut state = Box::new(AppState::new());
        state.instance = instance;
        let title = wide("Unicode Tray");
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_POPUP,
            0,
            0,
            WINDOW_WIDTH,
            WINDOW_HEIGHT,
            None,
            None,
            Some(instance),
            Some(
                (&mut *state as *mut AppState).cast::<std::ffi::c_void>()
                    as *const std::ffi::c_void,
            ),
        )?;
        state.hwnd = hwnd;

        if let Err(error) = RegisterHotKey(
            Some(hwnd),
            HOTKEY_ID,
            MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
            VK_U_CODE,
        ) {
            let message = wide(&format!(
                "Не удалось зарегистрировать Ctrl+Alt+U. Возможно, сочетание уже занято другой программой.\n\n{error}"
            ));
            let caption = wide("Unicode Tray");
            let _ = MessageBoxW(None, PCWSTR(message.as_ptr()), PCWSTR(caption.as_ptr()), windows::Win32::UI::WindowsAndMessaging::MB_ICONWARNING);
            let _ = DestroyWindow(hwnd);
            return Ok(());
        }
        state.hotkey_registered = true;

        if let Err(error) = add_tray_icon(&mut state) {
            let _ = DestroyWindow(hwnd);
            return Err(error);
        }

        let mut message = MSG::default();
        loop {
            let status = GetMessageW(&mut message, None, 0, 0);
            if status.0 == -1 {
                let error = Error::from_thread();
                let _ = DestroyWindow(hwnd);
                return Err(error);
            }
            if !status.as_bool() {
                break;
            }
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }

        Ok(())
    }
}

pub fn show_startup_error(message: &str) {
    unsafe {
        let title = wide("Unicode Tray — ошибка запуска");
        let body = wide(message);
        let _ = MessageBoxW(None, PCWSTR(body.as_ptr()), PCWSTR(title.as_ptr()), windows::Win32::UI::WindowsAndMessaging::MB_ICONERROR);
    }
}

unsafe fn add_tray_icon(state: &mut AppState) -> windows::core::Result<()> {
    if state.tray_added {
        return Ok(());
    }

    // Встроенный PNG декодируется Windows в настоящий HICON; никаких файлов
    // рядом с exe и системной заглушки IDI_APPLICATION не требуется.
    let icon = CreateIconFromResourceEx(
        &TRAY_ICON_BYTES.0,
        true,
        0x0003_0000,
        32,
        32,
        LR_DEFAULTCOLOR,
    )?;
    state.tray_icon = icon;
    let mut tip = [0u16; 128];
    let encoded = "Unicode Tray — Ctrl+Alt+U".encode_utf16().collect::<Vec<_>>();
    let copy_len = encoded.len().min(tip.len() - 1);
    tip[..copy_len].copy_from_slice(&encoded[..copy_len]);

    let data = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: state.hwnd,
        uID: TRAY_ID,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        uCallbackMessage: TRAY_MESSAGE,
        hIcon: state.tray_icon,
        szTip: tip,
        ..Default::default()
    };
    if Shell_NotifyIconW(NIM_ADD, &data).as_bool() {
        state.tray_added = true;
        Ok(())
    } else {
        let _ = DestroyIcon(state.tray_icon);
        state.tray_icon = windows::Win32::UI::WindowsAndMessaging::HICON::default();
        Err(Error::from_thread())
    }
}

unsafe fn remove_tray_icon(state: &mut AppState) {
    if state.tray_added {
        let data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: state.hwnd,
            uID: TRAY_ID,
            ..Default::default()
        };
        let _ = Shell_NotifyIconW(NIM_DELETE, &data);
        state.tray_added = false;
    }
    if !state.tray_icon.0.is_null() {
        let _ = DestroyIcon(state.tray_icon);
        state.tray_icon = windows::Win32::UI::WindowsAndMessaging::HICON::default();
    }
}

unsafe fn set_tray_icon_hidden(state: &mut AppState, hidden: bool) {
    if hidden {
        remove_tray_icon(state);
        state.hide_tray_icon = true;
    } else {
        match add_tray_icon(state) {
            Ok(()) => state.hide_tray_icon = false,
            Err(error) => {
                let body = wide(&format!("Не удалось вернуть значок в системный трей.\\n\\n{error}"));
                let caption = wide("Unicode Tray");
                let _ = MessageBoxW(Some(state.hwnd), PCWSTR(body.as_ptr()), PCWSTR(caption.as_ptr()), windows::Win32::UI::WindowsAndMessaging::MB_ICONWARNING);
                state.hide_tray_icon = true;
            }
        }
    }
    state.invalidate();
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState;

    if message == WM_NCCREATE {
        let create = &*(lparam.0 as *const CREATESTRUCTW);
        let ptr = create.lpCreateParams as *mut AppState;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, ptr as isize);
        return LRESULT(1);
    }

    if state_ptr.is_null() {
        return DefWindowProcW(hwnd, message, wparam, lparam);
    }

    let state = &mut *state_ptr;

    match message {
        WM_NCHITTEST => {
            // Возвращаем HTCAPTION для свободной части шапки: Windows сама
            // выполняет захват мыши и переносит borderless-окно.
            let mut point = POINT {
                x: (lparam.0 as i16) as i32,
                y: ((lparam.0 >> 16) as i16) as i32,
            };
            if ScreenToClient(hwnd, &mut point).as_bool()
                && (12..=708).contains(&point.x)
                && !(386..=523).contains(&point.x)
                && (8..=56).contains(&point.y)
            {
                LRESULT(HTCAPTION as isize)
            } else {
                DefWindowProcW(hwnd, message, wparam, lparam)
            }
        }
        WM_HOTKEY if wparam.0 as i32 == HOTKEY_ID => {
            toggle_window(state);
            LRESULT(0)
        }
        WM_PAINT => {
            let mut paint = PAINTSTRUCT::default();
            BeginPaint(hwnd, &mut paint);

            if state.visible {
                if state.renderer.is_none() {
                    match Renderer::new(hwnd) {
                        Ok(renderer) => state.renderer = Some(renderer),
                        Err(error) => {
                            if !state.render_error_shown {
                                state.render_error_shown = true;
                                let body = wide(&format!("Не удалось создать D3D11/Direct2D renderer.\n\n{error}"));
                                let caption = wide("Unicode Tray — ошибка графики");
                                let _ = MessageBoxW(Some(hwnd), PCWSTR(body.as_ptr()), PCWSTR(caption.as_ptr()), windows::Win32::UI::WindowsAndMessaging::MB_ICONERROR);
                            }
                            hide_window(state);
                        }
                    }
                }

                let query = state.query_string();
                let results = catalog::search_with_options(&query, state.category, state.case_pair_sort);
                state.selected = state.selected.min(results.len().saturating_sub(1));
                let max_scroll = results.len().saturating_sub(VISIBLE_ITEMS);
                state.scroll = state.scroll.min(max_scroll);
                let model = UiModel {
                    query: &query,
                    category: state.category,
                    results: &results,
                    scroll: state.scroll,
                    selected: state.selected,
                    hovered: state.hovered,
                    caret_index: state.caret_index.min(state.query.len()),
                    search_focused: state.search_focused,
                    caret_visible: state.caret_visible,
                    case_pair_sort: state.case_pair_sort,
                    composer_open: state.compose_open,
                    hide_tray_icon: state.hide_tray_icon,
                };
                let render_result = if let Some(renderer) = state.renderer.as_mut() {
                    renderer.render(&model)
                } else {
                    Ok(())
                };

                if let Err(error) = render_result {
                    state.renderer = None;
                    if !state.render_error_shown {
                        state.render_error_shown = true;
                        let body = wide(&format!("Ошибка вывода кадра Direct3D.\n\n{error}"));
                        let caption = wide("Unicode Tray — ошибка графики");
                        let _ = MessageBoxW(Some(hwnd), PCWSTR(body.as_ptr()), PCWSTR(caption.as_ptr()), windows::Win32::UI::WindowsAndMessaging::MB_ICONERROR);
                    }
                    hide_window(state);
                }
            }

            EndPaint(hwnd, &paint);
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        WM_SETFOCUS => {
            state.search_focused = true;
            state.caret_visible = true;
            let _ = SetTimer(Some(hwnd), CARET_TIMER_ID, 530, None);
            state.invalidate();
            LRESULT(0)
        }
        WM_EXITSIZEMOVE => {
            let mut rect = RECT::default();
            if GetWindowRect(hwnd, &mut rect).is_ok() {
                let max_x = (GetSystemMetrics(SM_CXSCREEN) - WINDOW_WIDTH).max(0);
                let max_y = (GetSystemMetrics(SM_CYSCREEN) - WINDOW_HEIGHT).max(0);
                state.last_position = Some((rect.left.clamp(0, max_x), rect.top.clamp(0, max_y)));
            }
            LRESULT(0)
        }
        WM_KILLFOCUS => {
            let next_focus = HWND(wparam.0 as *mut c_void);
            let focus_moves_to_composer = state.compose_open
                && (next_focus == state.compose_hwnd
                    || next_focus == state.compose_edit
                    || next_focus == state.compose_copy
                    || next_focus == state.compose_clear);
            state.search_focused = false;
            state.caret_visible = false;
            let _ = KillTimer(Some(hwnd), CARET_TIMER_ID);
            if state.visible && !focus_moves_to_composer {
                hide_window(state);
            } else {
                state.invalidate();
            }
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == CARET_TIMER_ID => {
            if state.search_focused {
                state.caret_visible = !state.caret_visible;
                state.invalidate();
            }
            LRESULT(0)
        }
        WM_CHAR => {
            if state.search_focused {
                let unit = wparam.0 as u16;
                if unit == 8 {
                    remove_utf16_scalar_before(&mut state.query, &mut state.caret_index);
                } else if unit >= 0x20 && unit != 0x7f {
                    let index = state.caret_index.min(state.query.len());
                    state.query.insert(index, unit);
                    state.caret_index = index + 1;
                }
                state.scroll = 0;
                state.selected = 0;
                state.hovered = None;
                state.caret_visible = true;
                state.invalidate();
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            match wparam.0 as u32 {
                value if value == VK_ESCAPE.0 as u32 => hide_window(state),
                value if value == VK_RETURN.0 as u32 => copy_selected(state),
                value if value == VK_DOWN.0 as u32 => move_selection(state, GRID_COLUMNS as i32),
                value if value == VK_UP.0 as u32 => move_selection(state, -(GRID_COLUMNS as i32)),
                value if value == VK_RIGHT.0 as u32 && state.search_focused => {
                    state.caret_index = next_utf16_boundary(&state.query, state.caret_index);
                    state.caret_visible = true;
                    state.invalidate();
                }
                value if value == VK_LEFT.0 as u32 && state.search_focused => {
                    state.caret_index = previous_utf16_boundary(&state.query, state.caret_index);
                    state.caret_visible = true;
                    state.invalidate();
                }
                value if value == VK_HOME.0 as u32 && state.search_focused => {
                    state.caret_index = 0;
                    state.caret_visible = true;
                    state.invalidate();
                }
                value if value == VK_END.0 as u32 && state.search_focused => {
                    state.caret_index = state.query.len();
                    state.caret_visible = true;
                    state.invalidate();
                }
                value if value == VK_RIGHT.0 as u32 => move_selection(state, 1),
                value if value == VK_LEFT.0 as u32 => move_selection(state, -1),
                _ => {}
            }
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam.0 >> 16) & 0xffff) as u16 as i16;
            let results = state.results();
            let max_scroll = results.len().saturating_sub(VISIBLE_ITEMS);
            if delta < 0 {
                state.scroll = (state.scroll + GRID_COLUMNS).min(max_scroll);
            } else {
                state.scroll = state.scroll.saturating_sub(GRID_COLUMNS);
            }
            state.selected = state.scroll;
            state.invalidate();
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let x = (lparam.0 & 0xffff) as u16 as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xffff) as u16 as i16 as i32;
            let hovered = hit_test_symbol(x, y).map(|visible| state.scroll + visible);
            if hovered != state.hovered {
                state.hovered = hovered;
                state.invalidate();
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let x = (lparam.0 & 0xffff) as u16 as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xffff) as u16 as i16 as i32;
            if hit_test_composer_button(x, y) {
                open_composer(state);
            } else if hit_test_tray_visibility(x, y) {
                set_tray_icon_hidden(state, !state.hide_tray_icon);
            } else if hit_test_case_sort(x, y) {
                state.case_pair_sort = !state.case_pair_sort;
                state.scroll = 0;
                state.selected = 0;
                state.hovered = None;
                state.invalidate();
            } else if hit_test_search(x, y) {
                focus_search(state);
                let _ = SetFocus(Some(hwnd));
            } else if let Some(category) = hit_test_category(x, y) {
                unfocus_search(state);
                state.category = category;
                state.scroll = 0;
                state.selected = 0;
                state.hovered = None;
                state.invalidate();
            } else if let Some(visible_index) = hit_test_symbol(x, y) {
                unfocus_search(state);
                state.selected = state.scroll + visible_index;
                copy_selected(state);
            } else {
                unfocus_search(state);
            }
            LRESULT(0)
        }
        message if message == TRAY_MESSAGE => {
            match lparam.0 as u32 {
                windows::Win32::UI::WindowsAndMessaging::WM_LBUTTONUP
                | windows::Win32::UI::WindowsAndMessaging::WM_LBUTTONDBLCLK => show_window(state),
                windows::Win32::UI::WindowsAndMessaging::WM_RBUTTONUP
                | windows::Win32::UI::WindowsAndMessaging::WM_CONTEXTMENU => show_tray_menu(state),
                _ => {}
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            if !state.compose_hwnd.0.is_null() {
                let composer = state.compose_hwnd;
                state.compose_open = false;
                let _ = DestroyWindow(composer);
            }
            remove_tray_icon(state);
            if state.hotkey_registered {
                let _ = UnregisterHotKey(Some(hwnd), HOTKEY_ID);
                state.hotkey_registered = false;
            }
            state.renderer = None;
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, message, wparam, lparam),
    }
}

unsafe fn toggle_window(state: &mut AppState) {
    if state.visible {
        hide_window(state);
    } else {
        show_window(state);
    }
}

unsafe fn show_window(state: &mut AppState) {
    let screen_w = GetSystemMetrics(SM_CXSCREEN);
    let screen_h = GetSystemMetrics(SM_CYSCREEN);
    let (x, y) = state.last_position.unwrap_or((
        (screen_w - WINDOW_WIDTH) / 2,
        (screen_h - WINDOW_HEIGHT) / 2,
    ));
    let _ = SetWindowPos(
        state.hwnd,
        Some(windows::Win32::UI::WindowsAndMessaging::HWND_TOPMOST),
        x.clamp(0, (screen_w - WINDOW_WIDTH).max(0)),
        y.clamp(0, (screen_h - WINDOW_HEIGHT).max(0)),
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        SWP_SHOWWINDOW,
    );
    state.query.clear();
    state.caret_index = 0;
    state.search_focused = true;
    state.caret_visible = true;
    let _ = SetTimer(Some(state.hwnd), CARET_TIMER_ID, 530, None);
    state.category = "Все";
    state.scroll = 0;
    state.selected = 0;
    state.hovered = None;
    state.visible = true;
    state.render_error_shown = false;
    let _ = ShowWindow(state.hwnd, SW_SHOW);
    let _ = SetForegroundWindow(state.hwnd);
    let _ = SetFocus(Some(state.hwnd));
    state.invalidate();
}

unsafe fn hide_window(state: &mut AppState) {
    state.visible = false;
    state.search_focused = false;
    state.caret_visible = false;
    let _ = KillTimer(Some(state.hwnd), CARET_TIMER_ID);
    let _ = ShowWindow(state.hwnd, SW_HIDE);
    // Освобождаем swap chain и D3D11-ресурсы, пока палитра не нужна.
    state.renderer = None;
    state.hovered = None;
}

unsafe fn move_selection(state: &mut AppState, direction: i32) {
    let results = state.results();
    if results.is_empty() {
        state.selected = 0;
        state.scroll = 0;
        state.invalidate();
        return;
    }

    if direction > 0 {
        state.selected = state
            .selected
            .saturating_add(direction as usize)
            .min(results.len() - 1);
    } else {
        state.selected = state.selected.saturating_sub(direction.unsigned_abs() as usize);
    }

    if state.selected < state.scroll {
        state.scroll = state.selected;
    } else if state.selected >= state.scroll + VISIBLE_ITEMS {
        state.scroll = state.selected - VISIBLE_ITEMS + 1;
    }
    state.invalidate();
}

unsafe fn copy_selected(state: &mut AppState) {
    let results = state.results();
    let Some(item) = results.get(state.selected) else {
        return;
    };
    let value = item.copy_text.clone();
    let code = item.code.clone();

    if state.compose_open && !state.compose_edit.0.is_null() {
        // EM_REPLACESEL вставляет всю UTF-16-строку в текущую позицию
        // редактора, заменяя выделение и корректно сохраняя surrogate pairs.
        let insertion = wide(&value);
        let _ = SendMessageW(
            state.compose_edit,
            EM_REPLACESEL,
            Some(WPARAM(1)),
            Some(LPARAM(insertion.as_ptr() as isize)),
        );
        if !state.compose_status.0.is_null() {
            let status = wide(&format!("Добавлено: {code}"));
            let _ = SetWindowTextW(state.compose_status, PCWSTR(status.as_ptr()));
        }
    } else if copy_unicode_text(state.hwnd, &value).is_ok() {
        hide_window(state);
    }
}

unsafe fn copy_unicode_text(hwnd: HWND, value: &str) -> windows::core::Result<()> {
    let mut units: Vec<u16> = value.encode_utf16().collect();
    units.push(0);

    // Подготавливаем память до EmptyClipboard: если выделение не удастся,
    // текущее содержимое буфера обмена останется нетронутым.
    let global = GlobalAlloc(GMEM_MOVEABLE, units.len() * size_of::<u16>())?;
    let destination = GlobalLock(global) as *mut u16;
    if destination.is_null() {
        let error = Error::from_thread();
        let _ = GlobalFree(Some(global));
        return Err(error);
    }
    std::ptr::copy_nonoverlapping(units.as_ptr(), destination, units.len());
    let _ = GlobalUnlock(global);

    if let Err(error) = OpenClipboard(Some(hwnd)) {
        let _ = GlobalFree(Some(global));
        return Err(error);
    }

    let result: windows::core::Result<()> = (|| {
        EmptyClipboard()?;
        SetClipboardData(CF_UNICODETEXT, Some(HANDLE(global.0)))?;
        Ok(())
    })();

    // SetClipboardData передаёт владение HGLOBAL системе только при успехе.
    if result.is_err() {
        let _ = GlobalFree(Some(global));
    }
    let _ = CloseClipboard();
    result
}

fn previous_utf16_boundary(buffer: &[u16], position: usize) -> usize {
    let position = position.min(buffer.len());
    if position >= 2
        && (0xDC00..=0xDFFF).contains(&buffer[position - 1])
        && (0xD800..=0xDBFF).contains(&buffer[position - 2])
    {
        position - 2
    } else {
        position.saturating_sub(1)
    }
}

fn next_utf16_boundary(buffer: &[u16], position: usize) -> usize {
    let position = position.min(buffer.len());
    if position + 1 < buffer.len()
        && (0xD800..=0xDBFF).contains(&buffer[position])
        && (0xDC00..=0xDFFF).contains(&buffer[position + 1])
    {
        position + 2
    } else {
        (position + 1).min(buffer.len())
    }
}

fn remove_utf16_scalar_before(buffer: &mut Vec<u16>, caret: &mut usize) {
    *caret = (*caret).min(buffer.len());
    if *caret == 0 {
        return;
    }
    let start = previous_utf16_boundary(buffer, *caret);
    buffer.drain(start..*caret);
    *caret = start;
}

unsafe fn focus_search(state: &mut AppState) {
    state.search_focused = true;
    state.caret_visible = true;
    state.caret_index = state.caret_index.min(state.query.len());
    let _ = SetTimer(Some(state.hwnd), CARET_TIMER_ID, 530, None);
    state.invalidate();
}

unsafe fn unfocus_search(state: &mut AppState) {
    state.search_focused = false;
    state.caret_visible = false;
    let _ = KillTimer(Some(state.hwnd), CARET_TIMER_ID);
    state.invalidate();
}

fn hit_test_composer_button(x: i32, y: i32) -> bool {
    (386..=523).contains(&x) && (16..=52).contains(&y)
}

fn hit_test_case_sort(x: i32, y: i32) -> bool {
    (601..=698).contains(&x) && (68..=103).contains(&y)
}

fn hit_test_tray_visibility(x: i32, y: i32) -> bool {
    (535..=700).contains(&x) && (548..=580).contains(&y)
}

fn hit_test_search(x: i32, y: i32) -> bool {
    (20..=600).contains(&x) && (62..=109).contains(&y)
}

fn hit_test_category(x: i32, y: i32) -> Option<&'static str> {
    for (index, category) in CATEGORIES.iter().enumerate() {
        let row = index / 6;
        let col = index % 6;
        let left = 20 + col as i32 * 114;
        let top = 122 + row as i32 * 33;
        if x >= left && x <= left + 108 && y >= top && y <= top + 26 {
            return Some(category);
        }
    }
    None
}

fn hit_test_symbol(x: i32, y: i32) -> Option<usize> {
    let local_x = x - 20;
    let local_y = y - 222;
    if local_x < 0 || local_y < 0 {
        return None;
    }
    let col = (local_x / 85) as usize;
    let row = (local_y / 65) as usize;
    if col >= GRID_COLUMNS || row >= 5 {
        return None;
    }
    let within_x = local_x % 85;
    let within_y = local_y % 65;
    if within_x > 80 || within_y > 59 {
        return None;
    }
    Some(row * GRID_COLUMNS + col)
}

unsafe fn show_tray_menu(state: &mut AppState) {
    let menu = match CreatePopupMenu() {
        Ok(menu) => menu,
        Err(_) => return,
    };
    let open = wide("Открыть Unicode Tray");
    let compose = wide("Сборка текста");
    let hide = wide("Скрыть в трее");
    let exit = wide("Выход");
    let _ = AppendMenuW(menu, MF_STRING, MENU_OPEN, PCWSTR(open.as_ptr()));
    let _ = AppendMenuW(menu, MF_STRING, MENU_COMPOSE, PCWSTR(compose.as_ptr()));
    let _ = AppendMenuW(menu, MF_STRING, MENU_HIDE_TRAY, PCWSTR(hide.as_ptr()));
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR(null()));
    let _ = AppendMenuW(menu, MF_STRING, MENU_EXIT, PCWSTR(exit.as_ptr()));

    let mut point = POINT::default();
    let _ = GetCursorPos(&mut point);
    let _ = SetForegroundWindow(state.hwnd);
    let selected = TrackPopupMenu(
        menu,
        TPM_RETURNCMD | TPM_RIGHTBUTTON,
        point.x,
        point.y,
        Some(0),
        state.hwnd,
        None,
    );
    let _ = PostMessageW(Some(state.hwnd), WM_NULL, WPARAM(0), LPARAM(0));
    let _ = DestroyMenu(menu);

    match selected.0 as usize {
        MENU_OPEN => show_window_from_ptr(state.hwnd),
        MENU_COMPOSE => show_composer_from_ptr(state.hwnd),
        MENU_HIDE_TRAY => set_tray_icon_hidden(state, true),
        MENU_EXIT => {
            let _ = DestroyWindow(state.hwnd);
        }
        _ => {}
    }
}

unsafe fn open_composer(state: &mut AppState) {
    if state.compose_hwnd.0.is_null() {
        let class_name = wide("UnicodeTrayComposerWindowClass");
        let title = wide("Unicode Tray — Сборка текста");
        let screen_w = GetSystemMetrics(SM_CXSCREEN);
        let screen_h = GetSystemMetrics(SM_CYSCREEN);
        let y;
        let x;
        if state.last_position.is_none() {
            // При первом открытии аккуратно выравниваем пару окон по центру.
            // После ручного перемещения положение палитры больше не сбрасываем.
            let group_width = WINDOW_WIDTH + 12 + COMPOSER_WIDTH;
            let group_x = ((screen_w - group_width) / 2).max(0);
            let palette_y = ((screen_h - WINDOW_HEIGHT) / 2).max(0);
            x = group_x + WINDOW_WIDTH + 12;
            y = ((screen_h - COMPOSER_HEIGHT) / 2).max(0);
            let _ = SetWindowPos(
                state.hwnd,
                Some(windows::Win32::UI::WindowsAndMessaging::HWND_TOPMOST),
                group_x,
                palette_y,
                WINDOW_WIDTH,
                WINDOW_HEIGHT,
                SWP_SHOWWINDOW,
            );
            state.last_position = Some((group_x, palette_y));
        } else {
            let mut palette = RECT::default();
            let _ = GetWindowRect(state.hwnd, &mut palette);
            let right_side = palette.right + 12;
            let left_side = palette.left - COMPOSER_WIDTH - 12;
            x = if right_side + COMPOSER_WIDTH <= screen_w {
                right_side
            } else if left_side >= 0 {
                left_side
            } else {
                (screen_w - COMPOSER_WIDTH).clamp(0, screen_w.max(0))
            };
            y = palette.top.clamp(0, (screen_h - COMPOSER_HEIGHT).max(0));
        }
        let pointer = (state as *mut AppState).cast::<c_void>();
        let composer = match CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_OVERLAPPEDWINDOW,
            x,
            y,
            COMPOSER_WIDTH,
            COMPOSER_HEIGHT,
            None,
            None,
            Some(state.instance),
            Some(pointer as *const c_void),
        ) {
            Ok(hwnd) => hwnd,
            Err(error) => {
                let body = wide(&format!("Не удалось открыть окно сборки текста.\n\n{error}"));
                let caption = wide("Unicode Tray");
                let _ = MessageBoxW(Some(state.hwnd), PCWSTR(body.as_ptr()), PCWSTR(caption.as_ptr()), windows::Win32::UI::WindowsAndMessaging::MB_ICONERROR);
                return;
            }
        };
        state.compose_hwnd = composer;

        let edit_class = wide("EDIT");
        let empty = wide("");
        let edit = CreateWindowExW(
            WS_EX_CLIENTEDGE,
            PCWSTR(edit_class.as_ptr()),
            PCWSTR(empty.as_ptr()),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL
                | WINDOW_STYLE(ES_MULTILINE as u32)
                | WINDOW_STYLE(ES_AUTOVSCROLL as u32)
                | WINDOW_STYLE(ES_WANTRETURN as u32),
            12,
            12,
            COMPOSER_WIDTH - 24,
            COMPOSER_HEIGHT - 78,
            Some(composer),
            None,
            Some(state.instance),
            None,
        );
        let button_class = wide("BUTTON");
        let copy_text = wide(COMPOSE_COPY_TEXT);
        let clear_text = wide(COMPOSE_CLEAR_TEXT);
        let status_class = wide("STATIC");
        let status_text = wide("Клик по символу в палитре добавляет его сюда.");
        let copy = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            PCWSTR(button_class.as_ptr()),
            PCWSTR(copy_text.as_ptr()),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP,
            0,
            0,
            112,
            30,
            Some(composer),
            None,
            Some(state.instance),
            None,
        );
        let clear = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            PCWSTR(button_class.as_ptr()),
            PCWSTR(clear_text.as_ptr()),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP,
            0,
            0,
            100,
            30,
            Some(composer),
            None,
            Some(state.instance),
            None,
        );
        let status = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            PCWSTR(status_class.as_ptr()),
            PCWSTR(status_text.as_ptr()),
            WS_CHILD | WS_VISIBLE,
            12,
            0,
            300,
            24,
            Some(composer),
            None,
            Some(state.instance),
            None,
        );

        match (edit, copy, clear, status) {
            (Ok(edit), Ok(copy), Ok(clear), Ok(status)) => {
                state.compose_edit = edit;
                state.compose_copy = copy;
                state.compose_clear = clear;
                state.compose_status = status;
            }
            _ => {
                let _ = DestroyWindow(composer);
                state.compose_hwnd = HWND::default();
                return;
            }
        }
    }

    state.compose_open = true;
    state.invalidate();
    layout_composer(state);
    let _ = ShowWindow(state.compose_hwnd, SW_SHOW);
    let _ = SetForegroundWindow(state.compose_hwnd);
    if !state.compose_edit.0.is_null() {
        let _ = SetFocus(Some(state.compose_edit));
    }
}

unsafe fn layout_composer(state: &AppState) {
    if state.compose_hwnd.0.is_null() {
        return;
    }
    let mut client = RECT::default();
    if GetClientRect(state.compose_hwnd, &mut client).is_err() {
        return;
    }
    let width = client.right - client.left;
    let height = client.bottom - client.top;
    let editor_height = (height - 64).max(90);
    if !state.compose_edit.0.is_null() {
        let _ = MoveWindow(state.compose_edit, 12, 12, (width - 24).max(120), editor_height, true);
    }
    if !state.compose_status.0.is_null() {
        let _ = MoveWindow(state.compose_status, 14, height - 42, (width - 250).max(100), 24, true);
    }
    if !state.compose_copy.0.is_null() {
        let _ = MoveWindow(state.compose_copy, width - 236, height - 48, 108, 30, true);
    }
    if !state.compose_clear.0.is_null() {
        let _ = MoveWindow(state.compose_clear, width - 120, height - 48, 108, 30, true);
    }
}

unsafe extern "system" fn composer_window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState;
    if message == WM_NCCREATE {
        let create = &*(lparam.0 as *const CREATESTRUCTW);
        let ptr = create.lpCreateParams as *mut AppState;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, ptr as isize);
        return LRESULT(1);
    }
    if state_ptr.is_null() {
        return DefWindowProcW(hwnd, message, wparam, lparam);
    }
    let state = &mut *state_ptr;

    match message {
        WM_SIZE => {
            layout_composer(state);
            LRESULT(0)
        }
        WM_COMMAND => {
            let sender = HWND(lparam.0 as *mut c_void);
            if sender == state.compose_copy {
                let mut buffer = vec![0u16; 65_536];
                let length = GetWindowTextW(state.compose_edit, &mut buffer).max(0) as usize;
                let value = String::from_utf16_lossy(&buffer[..length.min(buffer.len())]);
                if copy_unicode_text(hwnd, &value).is_ok() {
                    let message = wide("Весь текст скопирован в буфер обмена.");
                    let _ = SetWindowTextW(state.compose_status, PCWSTR(message.as_ptr()));
                }
            } else if sender == state.compose_clear {
                let empty = wide("");
                let _ = SetWindowTextW(state.compose_edit, PCWSTR(empty.as_ptr()));
                let status = wide("Поле очищено.");
                let _ = SetWindowTextW(state.compose_status, PCWSTR(status.as_ptr()));
                let _ = SetFocus(Some(state.compose_edit));
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            state.compose_open = false;
            let _ = ShowWindow(hwnd, SW_HIDE);
            state.invalidate();
            LRESULT(0)
        }
        WM_DESTROY => {
            state.compose_open = false;
            state.invalidate();
            state.compose_hwnd = HWND::default();
            state.compose_edit = HWND::default();
            state.compose_copy = HWND::default();
            state.compose_clear = HWND::default();
            state.compose_status = HWND::default();
            LRESULT(0)
        }
        WM_NCDESTROY => {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            DefWindowProcW(hwnd, message, wparam, lparam)
        }
        _ => DefWindowProcW(hwnd, message, wparam, lparam),
    }
}

unsafe fn show_composer_from_ptr(hwnd: HWND) {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState;
    if !ptr.is_null() {
        let state = &mut *ptr;
        // Пункт меню трея должен открыть обе панели: палитра остаётся
        // источником символов, редактор — местом для сборки строки.
        if !state.visible {
            show_window(state);
        }
        open_composer(state);
    }
}

unsafe fn show_window_from_ptr(hwnd: HWND) {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState;
    if !ptr.is_null() {
        show_window(&mut *ptr);
    }
}

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}


#[cfg(test)]
mod tests {
    use super::{next_utf16_boundary, previous_utf16_boundary, remove_utf16_scalar_before};

    #[test]
    fn caret_navigation_skips_surrogate_pairs() {
        let text: Vec<u16> = "A😀B".encode_utf16().collect();
        assert_eq!(previous_utf16_boundary(&text, 3), 1);
        assert_eq!(next_utf16_boundary(&text, 1), 3);
    }

    #[test]
    fn backspace_removes_one_unicode_scalar() {
        let mut text: Vec<u16> = "A😀B".encode_utf16().collect();
        let mut caret = 3;

        remove_utf16_scalar_before(&mut text, &mut caret);

        assert_eq!(String::from_utf16(&text).unwrap(), "AB");
        assert_eq!(caret, 1);
    }
}
