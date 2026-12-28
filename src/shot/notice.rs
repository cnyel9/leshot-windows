// LeShot: diambil dari WinRust HuhDept/WinRust commit 2f8823a0e900e64c2d295ff2504c4416e36c9b4d, MIT OR Apache-2.0. Diubah untuk LeShot: host tanpa tray, Video/Upload dipotong, label Indonesia. Lihat NOTICE.
//! Notice LeShot pengganti notice bar WinRust: hint standalone + pemberitahuan warna.
//! Diambil konsepnya dari WinRust shot/notice.rs, disederhanakan tanpa shell/topbar.
use super::*;
use std::sync::Mutex;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum NoticeBtn { Copy, Edit, Folder, Close, Prev, Next }

static LAST_SAY: Mutex<Option<String>> = Mutex::new(None);

pub(super) fn now_hms() -> String {
    let mut t: SYSTEMTIME = unsafe { zeroed() };
    unsafe { GetLocalTime(&mut t) };
    format!("{:02}:{:02}:{:02}", t.wHour, t.wMinute, t.wSecond)
}

pub(crate) unsafe fn success(path: &std::path::Path) {
    if opt(Opt::ShotHint) != 1 {
        let bar = BAR.load(Relaxed) as HWND;
        if !bar.is_null() { PostMessageW(bar, SNIP, 11, (!path.as_os_str().is_empty()) as isize); }
    }
}

pub(super) unsafe fn notice(bar: HWND, path: &std::path::Path, _plain: String) {
    let _ = bar;
    if opt(Opt::ShotHint) != 1 { success(path); }
}

pub(crate) unsafe fn say(bar: HWND, msg: String) {
    if let Ok(mut slot) = LAST_SAY.lock() { *slot = Some(msg); }
    if !bar.is_null() { PostMessageW(bar, SNIP, 15, 0); }
}

pub(crate) unsafe fn take_say() -> Option<String> {
    LAST_SAY.lock().ok().and_then(|mut s| s.take())
}

pub(crate) fn forget_notice() { super::auto_copy::forget(); }
pub(super) fn clear_saved_shots() {}
pub(super) unsafe fn arm(_bar: HWND) {}
pub(crate) fn notice_on() -> bool { super::auto_copy::on() }
pub(crate) fn notice_auto() -> Option<(bool, bool)> { super::auto_copy::status() }
pub(crate) fn notice_bmp() -> Option<HBITMAP> { super::auto_copy::bmp() }
pub(crate) fn notice_video() -> bool { false }
pub(crate) fn notice_data() -> (String, String, String, usize, usize) {
    match super::auto_copy::data() { Some((t, s)) => (t, s, String::new(), 1, 1), None => (String::new(), String::new(), String::new(), 0, 0) }
}
pub(crate) fn notice_remaining() -> f32 { 1.0 }
pub(crate) unsafe fn notice_tick(_bar: HWND) {}
pub(crate) unsafe fn notice_click(bar: HWND) { if super::auto_copy::on() { super::auto_copy::edit(bar); } }
pub(crate) unsafe fn notice_btn(bar: HWND, b: NoticeBtn) {
    if super::auto_copy::on() {
        match b { NoticeBtn::Edit => super::auto_copy::edit(bar), NoticeBtn::Copy => super::auto_copy::retry_copy(bar), NoticeBtn::Close => super::auto_copy::dismiss(bar), _ => {} }
    }
}

/// SNIP 2: overlay selesai, DONE berisi path ("" = clipboard saja).
pub(crate) unsafe fn clip_notice(bar: HWND) {
    let path = crate::clip::DONE.lock().ok().and_then(|mut d| d.take()).unwrap_or_default();
    notice(bar, std::path::Path::new(&path), String::new());
}
/// SNIP 11 ditangani host langsung (hint). Fungsi ini untuk kelengkapan protokol.
pub(crate) unsafe fn screenshot_notice(bar: HWND, saved: bool) { crate::clip::hint::show(bar, saved); }
/// SNIP 12: file tidak tersimpan.
pub(crate) unsafe fn unsaved_notice(bar: HWND, on_clipboard: bool) {
    say(bar, if on_clipboard { "Screenshot tidak tersimpan ke file, tapi ada di clipboard.".to_string() } else { "Screenshot gagal disimpan.".to_string() });
}
/// SNIP 13: warna dari lens, data dikelola clip::color_notice.
pub(crate) unsafe fn color_notice(bar: HWND, data: isize) { let msg = crate::clip::color_notice(data); if !msg.is_empty() { say(bar, msg); } }
