mod app;
mod calculator;
mod formulas;
mod history_display;
mod notes;
mod screenshot;
mod settings;
mod shortcuts;
mod storage;
mod theme;
mod workspaces;

pub fn run(args: Vec<String>) -> gpui::Result<()> {
    app::run(args)
}

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[cfg(windows)]
fn read_hkcu_dword(subkey: &str, name: &str) -> Option<u32> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
    let wide_subkey: Vec<u16> = std::ffi::OsStr::new(subkey)
        .encode_wide()
        .chain(Some(0))
        .collect();
    let wide_name: Vec<u16> = std::ffi::OsStr::new(name)
        .encode_wide()
        .chain(Some(0))
        .collect();
    let mut data: u32 = 0;
    let mut size: u32 = std::mem::size_of::<u32>() as u32;
    // SAFETY: `wide_subkey` and `wide_name` are NUL-terminated UTF-16 strings
    // and `data` / `size` are valid stack-allocated outputs.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide_subkey.as_ptr(),
            wide_name.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&mut data as *mut u32).cast(),
            &mut size,
        )
    };
    (status == 0).then_some(data)
}

#[cfg(windows)]
pub(super) fn system_accent_rgb() -> Option<(u8, u8, u8)> {
    use windows_sys::Win32::Graphics::Dwm::DwmGetColorizationColor;
    if let Some(abgr) = read_hkcu_dword(r"Software\Microsoft\Windows\DWM", "AccentColor") {
        let r = (abgr & 0xff) as u8;
        let g = ((abgr >> 8) & 0xff) as u8;
        let b = ((abgr >> 16) & 0xff) as u8;
        return Some((r, g, b));
    }
    let mut argb: u32 = 0;
    let mut opaque: i32 = 0;
    // SAFETY: both pointers refer to initialized stack integers.
    let hr = unsafe { DwmGetColorizationColor(&mut argb, &mut opaque) };
    if hr >= 0 {
        let r = ((argb >> 16) & 0xff) as u8;
        let g = ((argb >> 8) & 0xff) as u8;
        let b = (argb & 0xff) as u8;
        return Some((r, g, b));
    }
    None
}

#[cfg(not(windows))]
pub(super) fn system_accent_rgb() -> Option<(u8, u8, u8)> {
    None
}

#[cfg(windows)]
pub(super) fn system_uses_light_theme() -> Option<bool> {
    read_hkcu_dword(
        r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        "AppsUseLightTheme",
    )
    .map(|v| v != 0)
}

#[cfg(not(windows))]
pub(super) fn system_uses_light_theme() -> Option<bool> {
    None
}

#[cfg(all(windows, not(test)))]
pub(super) fn apply_window_chrome(
    window: &gpui::Window,
    dark: bool,
    bg: gpui::Rgba,
    text: gpui::Rgba,
    border: gpui::Rgba,
    always_on_top: bool,
) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows_sys::Win32::Graphics::Dwm::{
        DWMWA_BORDER_COLOR, DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE,
        DwmSetWindowAttribute,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetWindowPos,
    };

    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };
    let RawWindowHandle::Win32(handle) = handle.as_raw() else {
        return;
    };
    let hwnd = handle.hwnd.get() as windows_sys::Win32::Foundation::HWND;

    let colorref = |c: gpui::Rgba| -> u32 {
        let r = (c.r.clamp(0.0, 1.0) * 255.0).round() as u32;
        let g = (c.g.clamp(0.0, 1.0) * 255.0).round() as u32;
        let b = (c.b.clamp(0.0, 1.0) * 255.0).round() as u32;
        r | (g << 8) | (b << 16)
    };

    let dark_mode: i32 = i32::from(dark);
    let caption = colorref(bg);
    let title_text = colorref(text);
    let border_color = colorref(border);

    // SAFETY: `hwnd` is a valid Win32 window handle from GPUI and each attribute
    // pointer refers to a 4-byte `i32`/`u32` stack value matching its `cbAttribute`.
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            (&dark_mode as *const i32).cast(),
            std::mem::size_of::<i32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_CAPTION_COLOR as u32,
            (&caption as *const u32).cast(),
            std::mem::size_of::<u32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_TEXT_COLOR as u32,
            (&title_text as *const u32).cast(),
            std::mem::size_of::<u32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR as u32,
            (&border_color as *const u32).cast(),
            std::mem::size_of::<u32>() as u32,
        );
        let insert_after = if always_on_top {
            HWND_TOPMOST
        } else {
            HWND_NOTOPMOST
        };
        let _ = SetWindowPos(
            hwnd,
            insert_after,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

#[cfg(not(all(windows, not(test))))]
pub(super) fn apply_window_chrome(
    _window: &gpui::Window,
    _dark: bool,
    _bg: gpui::Rgba,
    _text: gpui::Rgba,
    _border: gpui::Rgba,
    _always_on_top: bool,
) {
}

#[cfg(windows)]
fn system_high_contrast() -> bool {
    use windows_sys::Win32::UI::{
        Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW},
        WindowsAndMessaging::{SPI_GETHIGHCONTRAST, SystemParametersInfoW},
    };
    let mut settings = HIGHCONTRASTW {
        cbSize: std::mem::size_of::<HIGHCONTRASTW>() as u32,
        dwFlags: 0,
        lpszDefaultScheme: std::ptr::null_mut(),
    };
    // The structure is sized and writable as required by SystemParametersInfoW.
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            settings.cbSize,
            (&mut settings as *mut HIGHCONTRASTW).cast(),
            0,
        )
    };
    ok != 0 && settings.dwFlags & HCF_HIGHCONTRASTON != 0
}

#[cfg(not(windows))]
fn system_high_contrast() -> bool {
    false
}
