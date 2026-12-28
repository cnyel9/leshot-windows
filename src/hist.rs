// Stub clipboard LeShot pengganti hist WinRust (tanpa riwayat clipboard).
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData,
};
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE};

pub(crate) unsafe fn open_clipboard(owner: HWND) -> bool {
    for _ in 0..10 {
        if OpenClipboard(owner) != 0 {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    false
}

pub(crate) unsafe fn set_text(owner: HWND, text: &str) -> bool {
    if !open_clipboard(owner) {
        return false;
    }
    EmptyClipboard();
    let wide: Vec<u16> = text.encode_utf16().chain([0]).collect();
    let bytes = wide.len() * 2;
    let mem = GlobalAlloc(GMEM_MOVEABLE, bytes);
    let mut ok = false;
    if !mem.is_null() {
        let dst = GlobalLock(mem) as *mut u16;
        if !dst.is_null() {
            std::ptr::copy_nonoverlapping(wide.as_ptr(), dst, wide.len());
            GlobalUnlock(mem);
            ok = !SetClipboardData(13, mem as _).is_null(); // CF_UNICODETEXT
        }
    }
    CloseClipboard();
    ok
}

pub(crate) unsafe fn get_text_capped(owner: HWND, cap: usize) -> Option<String> {
    if !open_clipboard(owner) {
        return None;
    }
    let mut out = None;
    let data = GetClipboardData(13);
    if !data.is_null() {
        let size = GlobalSize(data as _);
        let ptr = GlobalLock(data as _) as *const u16;
        if !ptr.is_null() && size >= 2 {
            let n = (size / 2).min(cap);
            let slice = std::slice::from_raw_parts(ptr, n);
            let end = slice.iter().position(|&c| c == 0).unwrap_or(n);
            out = Some(String::from_utf16_lossy(&slice[..end]));
            GlobalUnlock(data as _);
        }
    }
    CloseClipboard();
    out
}
