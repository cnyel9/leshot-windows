// LeShot: diambil dari WinRust HuhDept/WinRust commit 2f8823a0e900e64c2d295ff2504c4416e36c9b4d, MIT OR Apache-2.0. Diubah untuk LeShot: host tanpa tray, Video/Upload dipotong, label Indonesia. Lihat NOTICE.
//! shot LeShot: capture/save/copy/editor/notice dari WinRust topbar.
//! Perubahan LeShot: upload litterbox dibuang, notice bar diganti hint standalone.
use super::*;
use windows_sys::Win32::Graphics::Dwm::DwmGetWindowAttribute;

pub(crate) mod auto_copy;
mod capture;
pub(crate) mod notice;
mod editor;

pub(crate) use capture::{screenshot, window_shot, window_name, cfg_file, cfg, folder, user_folder, save_bitmap, copy_bitmap, encode};
pub(crate) use notice::{NoticeBtn, success, say, forget_notice, notice_on, notice_video, notice_auto, notice_bmp, notice_data, notice_remaining, notice_tick, notice_click, notice_btn, clip_notice, screenshot_notice, unsaved_notice, color_notice};
pub(crate) use editor::{open_editor, edit};
#[cfg(test)]
pub(crate) use editor::editor_class;
