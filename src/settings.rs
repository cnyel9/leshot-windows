// Stub LeShot: dialog simpan file pengganti settings::pick_file WinRust.
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::Controls::Dialogs::{GetSaveFileNameW, OPENFILENAMEW};
use std::path::PathBuf;

pub(crate) unsafe fn pick_file(owner: HWND, _save: bool, filter: &str, ext: &str, name: &str) -> Option<PathBuf> {
    let filter_w: Vec<u16> = filter.encode_utf16().chain([0, 0]).collect();
    let ext_w: Vec<u16> = ext.encode_utf16().chain([0]).collect();
    let mut buf = vec![0u16; 1024];
    let name_w: Vec<u16> = name.encode_utf16().collect();
    buf[..name_w.len().min(1023)].copy_from_slice(&name_w[..name_w.len().min(1023)]);
    let mut ofn: OPENFILENAMEW = std::mem::zeroed();
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = owner;
    ofn.lpstrFilter = filter_w.as_ptr();
    ofn.lpstrFile = buf.as_mut_ptr();
    ofn.nMaxFile = buf.len() as u32;
    ofn.lpstrDefExt = ext_w.as_ptr();
    ofn.Flags = 0x00000002 | 0x00000800; // OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST
    if GetSaveFileNameW(&mut ofn) == 0 {
        return None;
    }
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(PathBuf::from(String::from_utf16_lossy(&buf[..end])))
}
