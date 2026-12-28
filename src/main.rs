#![windows_subsystem = "windows"]
#![allow(unsafe_op_in_unsafe_fn)]
// LeShot - aplikasi tangkapan layar untuk Windows.
// Modul screenshot diambil dari WinRust (HuhDept/WinRust commit
// 2f8823a0e900e64c2d295ff2504c4416e36c9b4d), lisensi dual MIT OR Apache-2.0.
// Lihat NOTICE, LICENSE-MIT, LICENSE-APACHE. Host install/autostart/hook dari
// LeShot oleh Levv. Perubahan dari upstream ditandai di tiap file.

#[cfg(not(windows))]
fn main() {
    eprintln!("LeShot hanya untuk Windows.");
}

#[cfg(windows)]
fn main() {
    std::process::exit(run());
}

#[cfg(windows)]
#[macro_use]
extern crate winrust_common;

#[cfg(windows)]
pub(crate) use winrust_common as i18n;

#[cfg(windows)]
mod clip;
#[cfg(windows)]
mod shot;
#[cfg(windows)]
mod snip;
#[cfg(windows)]
mod shotcfg;
#[cfg(windows)]
mod shotup;
#[cfg(windows)]
mod shared;
#[cfg(windows)]
mod rec;
#[cfg(windows)]
mod hist;
#[cfg(windows)]
mod mac;
#[cfg(windows)]
mod settings;
#[cfg(windows)]
mod apps;
#[cfg(windows)]
mod bar_input;

#[cfg(windows)]
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    ffi::OsString,
    mem::{size_of, zeroed},
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::PathBuf,
    ptr::{null, null_mut},
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicIsize, Ordering, Ordering::Relaxed},
    },
};
#[cfg(windows)]
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{
        Dwm::{DwmGetWindowAttribute, DwmSetWindowAttribute},
        Gdi::*,
        GdiPlus::{
            FillModeAlternate, GdipAddPathArc, GdipClosePathFigure, GdipCreateFromHDC, GdipCreatePath,
            GdipCreatePen1, GdipCreateSolidFill, GdipDeleteBrush, GdipDeleteGraphics, GdipDeletePath,
            GdipDeletePen, GdipDrawLine, GdipDrawPath, GdipFillEllipse, GdipFillPath, GdipFillRectangle,
            GdipSetPenEndCap, GdipSetPenStartCap, GdipSetPixelOffsetMode, GdipSetSmoothingMode, GpBrush,
            GpGraphics, GpPath, GpPen, GpSolidFill, LineCapRound, PixelOffsetModeHalf, SmoothingModeAntiAlias,
            UnitPixel,
        },
    },
    System::{
        Com::CoTaskMemFree,
        DataExchange::*,
        LibraryLoader::GetModuleHandleW,
        Memory::*,
        Registry::*,
        SystemInformation::GetLocalTime,
        SystemServices::*,
        Threading::*,
    },
    UI::{
        Controls::*,
        HiDpi::*,
        Input::KeyboardAndMouse::*,
        Shell::*,
        WindowsAndMessaging::*,
    },
};

#[cfg(windows)]
pub(crate) use shot::{copy_bitmap, encode, open_editor, save_bitmap, window_name};

/// Host window tersembunyi LeShot, pengganti global BAR WinRust.
/// Modul screenshot WinRust memposting protokol SNIP ke sini.
#[cfg(windows)]
pub(crate) static BAR: AtomicIsize = AtomicIsize::new(0);
#[cfg(windows)]
pub(crate) const SNIP: u32 = WM_APP + 13;
#[cfg(windows)]
pub(crate) const WM_MOUSELEAVE: u32 = 0x02A3;

/// Opsi screenshot WinRust yang dipakai modul clip/shot. Nilai default upstream.
#[cfg(windows)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Opt {
    ColorRgb,
    NoSnip,
    PrtScRegion,
    PrtScWindows,
    RecMic,
    RecNoSound,
    ShotAutoCopy,
    ShotFormat,
    ShotHint,
    ShotLens,
    ShotNoClip,
    ShotNoFile,
    ShotQuality,
}

#[cfg(windows)]
static OPTS: Mutex<Option<HashMap<String, u32>>> = Mutex::new(None);

#[cfg(windows)]
fn opts_file() -> PathBuf {
    host::install_dir().join("leshot-shot-opts.txt")
}

#[cfg(windows)]
fn opt_key(o: Opt) -> &'static str {
    match o {
        Opt::ColorRgb => "color-rgb",
        Opt::NoSnip => "no-snip",
        Opt::PrtScRegion => "prtsc-region",
        Opt::PrtScWindows => "prtsc-windows",
        Opt::RecMic => "rec-mic",
        Opt::RecNoSound => "rec-no-sound",
        Opt::ShotAutoCopy => "shot-auto-copy",
        Opt::ShotFormat => "shot-format",
        Opt::ShotHint => "shot-hint",
        Opt::ShotLens => "shot-lens",
        Opt::ShotNoClip => "shot-no-clip",
        Opt::ShotNoFile => "shot-no-file",
        Opt::ShotQuality => "shot-quality",
    }
}

#[cfg(windows)]
pub(crate) fn opt(o: Opt) -> u32 {
    let mut guard = OPTS.lock().unwrap();
    if guard.is_none() {
        let mut map = HashMap::new();
        if let Ok(text) = std::fs::read_to_string(opts_file()) {
            for line in text.lines() {
                if let Some((k, v)) = line.split_once('=') {
                    if let Ok(n) = v.trim().parse::<u32>() {
                        map.insert(k.trim().to_string(), n);
                    }
                }
            }
        }
        *guard = Some(map);
    }
    // kaca pembesar nyala default, file opts lama shot-lens=0 tetap opt-out.
    guard.as_ref().unwrap().get(opt_key(o)).copied().unwrap_or(match o {
        Opt::ShotLens => 1,
        _ => 0,
    })
}

#[cfg(windows)]
pub(crate) fn set_opt(o: Opt, value: u32) {
    let _ = opt(o); // muat dulu
    let mut guard = OPTS.lock().unwrap();
    let map = guard.as_mut().unwrap();
    map.insert(opt_key(o).to_string(), value);
    let text: String = map.iter().map(|(k, v)| format!("{k}={v}\n")).collect();
    drop(guard);
    let _ = std::fs::create_dir_all(host::install_dir());
    let _ = winrust_common::style::write_atomic_bytes(&opts_file(), text.as_bytes());
}

/// File data LeShot di %LOCALAPPDATA%\LeShot (pengganti appdata_file WinRust).
#[cfg(windows)]
pub(crate) fn appdata_file(name: &str) -> PathBuf {
    let dir = host::install_dir();
    let _ = std::fs::create_dir_all(&dir);
    dir.join(name)
}

#[cfg(windows)]
pub(crate) unsafe fn force_fg(hwnd: HWND) {
    if hwnd.is_null() {
        return;
    }
    AllowSetForegroundWindow(u32::MAX);
    SetForegroundWindow(hwnd);
    BringWindowToTop(hwnd);
}

/// Gaya visual LeShot: sudut membulat seperti WinRust normal.
#[cfg(windows)]
pub(crate) struct LeStyle;
#[cfg(windows)]
impl LeStyle {
    pub(crate) fn square(&self) -> bool {
        false
    }
}
#[cfg(windows)]
pub(crate) fn style() -> LeStyle {
    LeStyle
}

#[cfg(windows)]
mod host {
use super::*;
use std::ffi::OsString;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::PathBuf;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::DataExchange::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Memory::*;
use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::SystemInformation::GetLocalTime;
use windows_sys::Win32::System::SystemServices::*;
use windows_sys::Win32::UI::Controls::*;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const CF_DIBV5: u32 = 17;
const WM_LESHOT_CAPTURE: u32 = WM_APP + 1;
const WM_LESHOT_STOP: u32 = WM_APP + 2;
const WM_LESHOT_VERSION: u32 = WM_APP + 3;
const BACKGROUND_VERSION: isize = 6;
const HIDDEN_CLASS: &str = "LeShotHiddenWindow";
const OVERLAY_CLASS: &str = "LeShotOverlayWindow";
const SETTINGS_CLASS: &str = "LeShotSettingsWindow";

static HOOK: AtomicIsize = AtomicIsize::new(0);
static HIDDEN_HWND: AtomicIsize = AtomicIsize::new(0);
static WIN_DOWN: AtomicBool = AtomicBool::new(false);
static SHIFT_DOWN: AtomicBool = AtomicBool::new(false);
static SUPPRESS_S_UP: AtomicBool = AtomicBool::new(false);
static USE_PRIMARY: AtomicBool = AtomicBool::new(true);
static USE_PRINTT: AtomicBool = AtomicBool::new(false);
static CAPTURE_OPEN: AtomicBool = AtomicBool::new(false);

pub(crate) fn wide(s: &str) -> Vec<u16> {
    OsString::from(s).encode_wide().chain([0]).collect()
}
fn wide_path(p: &std::path::Path) -> Vec<u16> {
    p.as_os_str().encode_wide().chain([0]).collect()
}
unsafe fn from_wide(ptr: *const u16) -> String {
    let mut len = 0;
    while *ptr.add(len) != 0 {
        len += 1;
    }
    OsString::from_wide(std::slice::from_raw_parts(ptr, len))
        .to_string_lossy()
        .into_owned()
}
fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

// ---------- path & config ----------
fn local_app_data() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}
pub(crate) fn install_dir() -> PathBuf {
    local_app_data().join("LeShot")
}
fn installed_exe() -> PathBuf {
    install_dir().join("LeShot.exe")
}
fn config_path() -> PathBuf {
    install_dir().join("config.txt")
}
fn start_menu_link() -> PathBuf {
    let appdata = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_default();
    appdata
        .join("Microsoft")
        .join("Windows")
        .join("Start Menu")
        .join("Programs")
        .join("LeShot Pengaturan.lnk")
}
fn load_config() {
    if let Ok(text) = std::fs::read_to_string(config_path()) {
        for line in text.lines() {
            let mut it = line.splitn(2, '=');
            let (k, v) = (it.next().unwrap_or(""), it.next().unwrap_or(""));
            match k.trim() {
                "primary" => USE_PRIMARY.store(v.trim() == "1", Ordering::SeqCst),
                "prtsc" => USE_PRINTT.store(v.trim() == "1", Ordering::SeqCst),
                _ => {}
            }
        }
    }
}
fn save_config() -> Result<(), String> {
    std::fs::create_dir_all(install_dir()).map_err(|e| format!("Gagal membuat folder LeShot: {e}"))?;
    let text = format!("primary={}
prtsc={}
", USE_PRIMARY.load(Ordering::SeqCst) as u8, USE_PRINTT.load(Ordering::SeqCst) as u8);
    std::fs::write(config_path(), text).map_err(|e| format!("Gagal menyimpan config: {e}"))
}
fn is_installed() -> bool {
    installed_exe().exists()
}
fn current_exe() -> PathBuf {
    std::env::current_exe().unwrap_or_default()
}
fn running_from_install() -> bool {
    current_exe()
        .canonicalize()
        .ok()
        .zip(installed_exe().canonicalize().ok())
        .map(|(a, b)| a == b)
        .unwrap_or(false)
}

// ---------- registry autostart ----------
unsafe fn set_autostart(on: bool) -> Result<(), String> {
    let mut key: HKEY = null_mut();
    let sub = wide("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    let rc = RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_SET_VALUE, &mut key);
    if rc != 0 { return Err(format!("Gagal membuka registry autostart (kode {rc}).")); }
    let name = wide("LeShot");
    let rc = if on {
        let cmd = format!("\"{}\" --background", installed_exe().display());
        let w = wide(&cmd);
        RegSetValueExW(key, name.as_ptr(), 0, REG_SZ, w.as_ptr() as *const u8, (w.len() * 2) as u32)
    } else {
        let rc = RegDeleteValueW(key, name.as_ptr());
        if rc == 2 { 0 } else { rc }
    };
    RegCloseKey(key);
    if rc != 0 { return Err(format!("Gagal mengubah autostart (kode {rc}).")); }
    Ok(())
}
unsafe fn autostart_on() -> bool {
    let mut key: HKEY = null_mut();
    let sub = wide("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    if RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_QUERY_VALUE, &mut key) != 0 {
        return false;
    }
    let name = wide("LeShot");
    let ok = RegQueryValueExW(key, name.as_ptr(), null_mut(), null_mut(), null_mut(), null_mut()) == 0;
    RegCloseKey(key);
    ok
}

fn make_start_menu_shortcut() -> Result<(), String> {
    let link = start_menu_link();
    if let Some(parent) = link.parent() { std::fs::create_dir_all(parent).map_err(|e| format!("Gagal membuat folder Start Menu: {e}"))?; }
    let script = format!("$s=(New-Object -ComObject WScript.Shell).CreateShortcut('{}');$s.TargetPath='{}';$s.Arguments='--settings';$s.Description='LeShot Pengaturan';$s.Save()", link.display().to_string().replace('\'', "''"), installed_exe().display().to_string().replace('\'', "''"));
    let status = std::process::Command::new("powershell").args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script]).status().map_err(|e| format!("Gagal membuat shortcut Start Menu: {e}"))?;
    if !status.success() { return Err("Gagal membuat shortcut Start Menu.".to_string()); }
    Ok(())
}

fn write_license_files() {
    let _ = std::fs::write(install_dir().join("LICENSE-MIT"), include_str!("../LICENSE-MIT"));
    let _ = std::fs::write(install_dir().join("LICENSE-APACHE"), include_str!("../LICENSE-APACHE"));
    let _ = std::fs::write(install_dir().join("NOTICE"), include_str!("../NOTICE"));
}

unsafe fn register_uninstall() -> Result<(), String> {
    let mut key: HKEY = null_mut();
    let sub = wide("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\LeShot");
    let rc = RegCreateKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, null_mut(), 0, KEY_SET_VALUE, null(), &mut key, null_mut());
    if rc != 0 { return Err(format!("Gagal mendaftarkan LeShot pada daftar aplikasi Windows (kode {rc}).")); }
    let set_sz = |name: &str, val: &str| {
        let w = wide(val);
        RegSetValueExW(key, wide(name).as_ptr(), 0, REG_SZ, w.as_ptr() as *const u8, (w.len() * 2) as u32)
    };
    let exe = installed_exe();
    set_sz("DisplayName", "LeShot");
    set_sz("DisplayVersion", "0.1.0");
    set_sz("Publisher", "Levv");
    set_sz("InstallLocation", &install_dir().display().to_string());
    set_sz("DisplayIcon", &exe.display().to_string());
    set_sz("UninstallString", &format!("\"{}\" --uninstall", exe.display()));
    let one: u32 = 1;
    for name in ["NoModify", "NoRepair"] {
        RegSetValueExW(key, wide(name).as_ptr(), 0, REG_DWORD, &one as *const u32 as *const u8, 4);
    }
    RegCloseKey(key);
    Ok(())
}

unsafe fn unregister_uninstall() {
    let sub = wide("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\LeShot");
    RegDeleteKeyW(HKEY_CURRENT_USER, sub.as_ptr());
}

unsafe fn find_hidden() -> HWND {
    FindWindowW(wide(HIDDEN_CLASS).as_ptr(), null())
}

unsafe fn query_background_version() -> Option<isize> {
    let h = find_hidden();
    if h.is_null() { return None; }
    let mut result: usize = 0;
    let ok = SendMessageTimeoutW(h, WM_LESHOT_VERSION, 0, 0, SMTO_ABORTIFHUNG, 500, &mut result);
    if ok == 0 { Some(0) } else { Some(result as isize) }
}

unsafe fn mutex_free() -> bool {
    let name = wide("Local\\LeShotBackgroundMutex");
    let h = OpenMutexW(0x0010_0000, 0, name.as_ptr());
    if h.is_null() { true } else { CloseHandle(h); false }
}

unsafe fn stop_background() -> Result<bool, String> {
    let h = find_hidden();
    if h.is_null() { return Ok(false); }
    let mut pid = 0u32;
    GetWindowThreadProcessId(h, &mut pid);
    if PostMessageW(h, WM_LESHOT_STOP, 0, 0) == 0 {
        return Err("Gagal mengirim perintah berhenti ke background LeShot lama.".to_string());
    }
    let proc = if pid != 0 { OpenProcess(0x0010_0000, 0, pid) } else { null_mut() };
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        let window_gone = find_hidden().is_null();
        let proc_gone = proc.is_null() || WaitForSingleObject(proc, 0) == WAIT_OBJECT_0;
        if window_gone && proc_gone && mutex_free() { break; }
        if std::time::Instant::now() >= deadline {
            if !proc.is_null() { CloseHandle(proc); }
            return Err("Background LeShot lama tidak berhenti dalam 5 detik. Tutup proses LeShot lama lalu coba lagi.".to_string());
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    if !proc.is_null() { CloseHandle(proc); }
    Ok(true)
}

unsafe fn start_background() -> Result<(), String> {
    if let Some(v) = query_background_version() {
        if v == BACKGROUND_VERSION { return Ok(()); }
        return Err(format!("Background LeShot versi lama masih jalan (versi {v}). Pasang ulang LeShot untuk memperbarui."));
    }
    let exe = if is_installed() { installed_exe() } else { current_exe() };
    let mut child = std::process::Command::new(&exe).arg("--background").spawn().map_err(|e| format!("Gagal menyalakan background LeShot: {e}"))?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        if query_background_version() == Some(BACKGROUND_VERSION) { return Ok(()); }
        if let Ok(Some(status)) = child.try_wait() {
            return Err(format!("Background LeShot berhenti sebelum siap (status {status})."));
        }
        if std::time::Instant::now() >= deadline {
            return Err("Background LeShot tidak menjawab handshake versi dalam 5 detik.".to_string());
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

unsafe fn msg_box(text: &str, title: &str) {
    MessageBoxW(null_mut(), wide(text).as_ptr(), wide(title).as_ptr(), MB_OK | MB_ICONINFORMATION);
}

unsafe fn do_install(show_msg: bool) -> Result<(), String> {
    load_config();
    std::fs::create_dir_all(install_dir()).map_err(|e| format!("Gagal membuat folder LeShot: {e}"))?;
    let was_running = !find_hidden().is_null();
    if !running_from_install() {
        stop_background()?;
        let src = current_exe();
        let tmp = install_dir().join("LeShot.exe.new");
        let copied = std::fs::copy(&src, &tmp).map_err(|e| format!("Gagal menyalin LeShot.exe: {e}"))?;
        let src_len = std::fs::metadata(&src).map(|m| m.len()).unwrap_or(0);
        if copied != src_len {
            let _ = std::fs::remove_file(&tmp);
            if was_running { let _ = start_background(); }
            return Err("Salinan LeShot.exe tidak utuh, pemasangan dibatalkan.".to_string());
        }
        // Geser exe lama ke .old dulu supaya rollback tetap punya exe utuh bila rename baru gagal.
        let old = install_dir().join("LeShot.exe.old");
        let _ = std::fs::remove_file(&old);
        let had_old = installed_exe().exists();
        if had_old {
            if let Err(e) = std::fs::rename(installed_exe(), &old) {
                let _ = std::fs::remove_file(&tmp);
                if was_running { let _ = start_background(); }
                return Err(format!("Gagal menggeser LeShot.exe lama: {e}"));
            }
        }
        if let Err(e) = std::fs::rename(&tmp, installed_exe()) {
            let _ = std::fs::remove_file(&tmp);
            if had_old { let _ = std::fs::rename(&old, installed_exe()); }
            if was_running { let _ = start_background(); }
            return Err(format!("Gagal memasang LeShot.exe baru: {e}"));
        }
        let _ = std::fs::remove_file(&old);
    } else if query_background_version() != Some(BACKGROUND_VERSION) {
        // Jalan dari folder install tapi background lama: restart supaya handshake versi 2.
        stop_background()?;
    }
    save_config()?;
    write_license_files();
    set_autostart(true)?;
    make_start_menu_shortcut()?;
    register_uninstall()?;
    start_background()?;
    if show_msg {
        msg_box("LeShot 0.1.0 berhasil dipasang dan sudah aktif.\nTekan Win+Shift+S untuk mengambil tangkapan layar.\nPengaturan tersedia di menu Start: LeShot Pengaturan.", "LeShot");
    }
    Ok(())
}

unsafe fn do_uninstall(show_msg: bool) -> Result<(), String> {
    stop_background()?;
    set_autostart(false)?;
    unregister_uninstall();
    let _ = std::fs::remove_file(start_menu_link());
    let _ = std::fs::remove_file(config_path());
    let _ = std::fs::remove_file(install_dir().join("leshot-shot.txt"));
    let _ = std::fs::remove_file(install_dir().join("leshot-shot-opts.txt"));
    if running_from_install() {
        let dir = install_dir();
        let script = format!("timeout /t 1 /nobreak >nul & del /q \"{}\\LeShot.exe\" & rmdir \"{}\"", dir.display(), dir.display());
        std::process::Command::new("cmd").args(["/c", &script]).spawn().map_err(|e| format!("Gagal menjadwalkan penghapusan LeShot.exe: {e}"))?;
    } else if installed_exe().exists() {
        std::fs::remove_file(installed_exe()).map_err(|e| format!("Gagal menghapus LeShot.exe terpasang: {e}"))?;
        let _ = std::fs::remove_dir(install_dir());
    }
    if show_msg {
        msg_box("LeShot telah dihapus. Win+Shift+S kembali menggunakan Snipping Tool bawaan Windows.", "LeShot");
    }
    Ok(())
}

// ---------- keyboard hook ----------
unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let kb = &*(lparam as *const KBDLLHOOKSTRUCT);
        if kb.flags & LLKHF_INJECTED != 0 {
            return CallNextHookEx(HOOK.load(Ordering::SeqCst) as HHOOK, code, wparam, lparam);
        }
        let vk = kb.vkCode;
        let down = wparam as u32 == WM_KEYDOWN || wparam as u32 == WM_SYSKEYDOWN;
        let up = wparam as u32 == WM_KEYUP || wparam as u32 == WM_SYSKEYUP;
        if vk == VK_LWIN as u32 || vk == VK_RWIN as u32 {
            WIN_DOWN.store(down, Ordering::SeqCst);
        }
        if vk == VK_LSHIFT as u32 || vk == VK_RSHIFT as u32 || vk == VK_SHIFT as u32 {
            SHIFT_DOWN.store(down, Ordering::SeqCst);
        }
        // Ambil alih Win+Shift+S
        if USE_PRIMARY.load(Ordering::SeqCst) && vk == b'S' as u32 {
            if down && WIN_DOWN.load(Ordering::SeqCst) && SHIFT_DOWN.load(Ordering::SeqCst) {
                SUPPRESS_S_UP.store(true, Ordering::SeqCst);
                // Masking vkE8 supaya Start menu tidak ikut terbuka saat Win dilepas
                let mut inputs: [INPUT; 2] = std::mem::zeroed();
                for (i, flags) in [0u32, KEYEVENTF_KEYUP].iter().enumerate() {
                    inputs[i].r#type = INPUT_KEYBOARD;
                    inputs[i].Anonymous.ki.wVk = 0xE8;
                    inputs[i].Anonymous.ki.dwFlags = *flags;
                    inputs[i].Anonymous.ki.dwExtraInfo = 0x4C535354;
                }
                SendInput(2, inputs.as_ptr(), std::mem::size_of::<INPUT>() as i32);
                let h = HIDDEN_HWND.load(Ordering::SeqCst) as HWND;
                if !h.is_null() {
                    PostMessageW(h, WM_LESHOT_CAPTURE, 0, 0);
                }
                return 1;
            }
            if up && SUPPRESS_S_UP.swap(false, Ordering::SeqCst) {
                return 1;
            }
        }
        // Opsional: PrtSc juga membuka LeShot
        if USE_PRINTT.load(Ordering::SeqCst) && vk == VK_SNAPSHOT as u32 && down {
            let h = HIDDEN_HWND.load(Ordering::SeqCst) as HWND;
            if !h.is_null() {
                PostMessageW(h, WM_LESHOT_CAPTURE, 0, 0);
            }
            return 1;
        }
    }
    CallNextHookEx(HOOK.load(Ordering::SeqCst) as HHOOK, code, wparam, lparam)
}

static TOAST_TEXT: Mutex<String> = Mutex::new(String::new());
unsafe extern "system" fn toast_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER => { DestroyWindow(hwnd); 0 }
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let dc = BeginPaint(hwnd, &mut ps);
            let mut r: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut r);
            let bg = CreateSolidBrush(rgb(22, 22, 24));
            FillRect(dc, &r, bg);
            DeleteObject(bg);
            SetBkMode(dc, TRANSPARENT as i32);
            SetTextColor(dc, rgb(245, 245, 247));
            let text = TOAST_TEXT.lock().map(|t| t.clone()).unwrap_or_default();
            let mut tr = RECT { left: r.left + 16, top: r.top + 8, right: r.right - 16, bottom: r.bottom - 8 };
            DrawTextW(dc, wide(&text).as_ptr(), -1, &mut tr, DT_CENTER | DT_VCENTER | DT_WORDBREAK | DT_NOPREFIX);
            EndPaint(hwnd, &ps);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}
unsafe fn show_toast(text: &str) {
    if let Ok(mut t) = TOAST_TEXT.lock() { *t = text.to_string(); }
    let hinst = GetModuleHandleW(null());
    let class = wide("LeShotToastWindow");
    let wc = WNDCLASSW { style: 0, lpfnWndProc: Some(toast_proc), cbClsExtra: 0, cbWndExtra: 0, hInstance: hinst, hIcon: null_mut(), hCursor: null_mut(), hbrBackground: null_mut(), lpszMenuName: null(), lpszClassName: class.as_ptr() };
    RegisterClassW(&wc);
    let mut pt: POINT = std::mem::zeroed();
    GetCursorPos(&mut pt);
    let mut info: MONITORINFO = std::mem::zeroed();
    info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
    GetMonitorInfoW(MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST), &mut info);
    let area = info.rcWork;
    let (w, h) = (460.min(area.right - area.left - 32), 64);
    let hwnd = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST, class.as_ptr(), null(), WS_POPUP | WS_VISIBLE, (area.left + area.right - w) / 2, area.bottom - h - 48, w, h, null_mut(), null_mut(), hinst, null());
    if !hwnd.is_null() { SetTimer(hwnd, 1, 3000, None); }
}

unsafe extern "system" fn hidden_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_LESHOT_CAPTURE => { crate::clip::start(false, 0); 0 }
        WM_LESHOT_STOP => { DestroyWindow(hwnd); 0 }
        WM_LESHOT_VERSION => BACKGROUND_VERSION,
        WM_HOTKEY => { PostMessageW(hwnd, WM_LESHOT_CAPTURE, 0, 0); 0 }
        crate::SNIP => {
            match w {
                2 => crate::shot::clip_notice(hwnd),
                11 => crate::clip::hint::show(hwnd, l != 0),
                12 => crate::shot::unsaved_notice(hwnd, l != 0),
                13 => crate::shot::color_notice(hwnd, l),
                14 => crate::shot::auto_copy::show_pending(hwnd),
                15 => { if let Some(text) = crate::shot::notice::take_say() { show_toast(&text); } }
                _ => {}
            }
            0
        }
        WM_DESTROY => {
            HIDDEN_HWND.store(0, Ordering::SeqCst);
            crate::BAR.store(0, Ordering::SeqCst);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}

unsafe fn run_background() {
    let mutex_name = wide("Local\\LeShotBackgroundMutex");
    let mut mutex = null_mut();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        mutex = CreateMutexW(null(), 1, mutex_name.as_ptr());
        if GetLastError() != ERROR_ALREADY_EXISTS { break; }
        if !mutex.is_null() { CloseHandle(mutex); }
        if std::time::Instant::now() >= deadline { return; }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    if mutex.is_null() { return; }
    load_config();
    let hinst = GetModuleHandleW(null());
    let class = wide(HIDDEN_CLASS);
    let wc = WNDCLASSW { style: 0, lpfnWndProc: Some(hidden_proc), cbClsExtra: 0, cbWndExtra: 0, hInstance: hinst, hIcon: null_mut(), hCursor: null_mut(), hbrBackground: null_mut(), lpszMenuName: null(), lpszClassName: class.as_ptr() };
    RegisterClassW(&wc);
    let hwnd = CreateWindowExW(0, class.as_ptr(), wide("LeShot").as_ptr(), 0, 0, 0, 0, 0, HWND_MESSAGE, null_mut(), hinst, null());
    if hwnd.is_null() { CloseHandle(mutex); return; }
    HIDDEN_HWND.store(hwnd as isize, Ordering::SeqCst);
    crate::BAR.store(hwnd as isize, Ordering::SeqCst);
    let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), hinst, 0);
    HOOK.store(hook as isize, Ordering::SeqCst);
    let hotkey_ok = RegisterHotKey(hwnd, 1, MOD_WIN | MOD_SHIFT | MOD_NOREPEAT, b'X' as u32) != 0;
    if hook.is_null() && !hotkey_ok {
        DestroyWindow(hwnd);
        CloseHandle(mutex);
        return;
    }
    let mut msg: MSG = std::mem::zeroed();
    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    if !hook.is_null() { UnhookWindowsHookEx(hook); }
    CloseHandle(mutex);
}

// ---------- capture ----------

// ---------- jendela pengaturan ----------
const ID_INSTALL: usize = 101;
const ID_TOGGLE: usize = 102;
const ID_PRIMARY: usize = 103;
const ID_PRTSC: usize = 104;
const ID_UNINSTALL: usize = 105;
const ID_CLOSE: usize = 106;
const ID_STATUS: usize = 107;

unsafe fn refresh_settings(hwnd: HWND) {
    let version = query_background_version();
    let running = version.is_some();
    let status = match version {
        Some(BACKGROUND_VERSION) => "Status: aktif. Tekan Win+Shift+S untuk mengambil tangkapan layar.".to_string(),
        Some(v) => format!("Status: versi lama ({v}) masih berjalan. Klik Pasang & Aktifkan untuk memperbarui."),
        None if is_installed() => "Status: terpasang tapi tidak jalan. Klik Nyalakan.".to_string(),
        None => "Status: belum terpasang. Klik Pasang & Aktifkan.".to_string(),
    };
    SetDlgItemTextW(hwnd, ID_STATUS as i32, wide(&status).as_ptr());
    SetDlgItemTextW(hwnd, ID_TOGGLE as i32, wide(if running { "Matikan LeShot" } else { "Nyalakan LeShot" }).as_ptr());
    SendDlgItemMessageW(hwnd, ID_PRIMARY as i32, BM_SETCHECK, if USE_PRIMARY.load(Ordering::SeqCst) { BST_CHECKED as usize } else { BST_UNCHECKED as usize }, 0);
    SendDlgItemMessageW(hwnd, ID_PRTSC as i32, BM_SETCHECK, if USE_PRINTT.load(Ordering::SeqCst) { BST_CHECKED as usize } else { BST_UNCHECKED as usize }, 0);
}

unsafe extern "system" fn settings_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_CREATE => {
            let hinst = GetModuleHandleW(null());
            let font = GetStockObject(DEFAULT_GUI_FONT) as HFONT;
            let mk = |class: &str, text: &str, style: u32, x: i32, y: i32, cw: i32, ch: i32, id: usize| {
                let c = CreateWindowExW(
                    0,
                    wide(class).as_ptr(),
                    wide(text).as_ptr(),
                    WS_CHILD | WS_VISIBLE | style,
                    x, y, cw, ch,
                    hwnd,
                    id as HMENU,
                    hinst,
                    null(),
                );
                SendMessageW(c, WM_SETFONT, font as WPARAM, 1);
                c
            };
            mk("STATIC", "LeShot - screenshot anotasi tanpa tray", SS_LEFT, 16, 14, 380, 22, 0);
            mk("STATIC", "", SS_LEFT, 16, 42, 380, 36, ID_STATUS);
            mk("BUTTON", "Pasang & Aktifkan", BS_PUSHBUTTON as u32, 16, 86, 180, 34, ID_INSTALL);
            mk("BUTTON", "Nyalakan LeShot", BS_PUSHBUTTON as u32, 206, 86, 180, 34, ID_TOGGLE);
            mk("BUTTON", "Win+Shift+S membuka LeShot", BS_AUTOCHECKBOX as u32, 16, 134, 320, 24, ID_PRIMARY);
            mk("BUTTON", "PrtSc juga membuka LeShot", BS_AUTOCHECKBOX as u32, 16, 162, 320, 24, ID_PRTSC);
            mk("STATIC", "Cadangan: Win+Shift+X. Copy: Enter/Ctrl+C. Save: Ctrl+S. Batal: Esc.\nModul screenshot dari WinRust (MIT OR Apache-2.0), lihat NOTICE.", SS_LEFT, 16, 196, 380, 40, 0);
            mk("BUTTON", "Copot LeShot", BS_PUSHBUTTON as u32, 16, 246, 180, 34, ID_UNINSTALL);
            mk("BUTTON", "Tutup", BS_PUSHBUTTON as u32, 206, 246, 180, 34, ID_CLOSE);
            load_config();
            refresh_settings(hwnd);
            0
        }
        WM_COMMAND => {
            match w & 0xFFFF {
                ID_INSTALL => {
                    if let Err(e) = do_install(false) { msg_box(&e, "LeShot"); }
                    refresh_settings(hwnd);
                }
                ID_TOGGLE => {
                    let result = if find_hidden().is_null() {
                        if !is_installed() { do_install(false) } else { start_background() }
                    } else { stop_background().map(|_| ()) };
                    if let Err(e) = result { msg_box(&e, "LeShot"); }
                    refresh_settings(hwnd);
                }
                ID_PRIMARY => {
                    let checked = SendDlgItemMessageW(hwnd, ID_PRIMARY as i32, BM_GETCHECK, 0, 0) == BST_CHECKED as isize;
                    USE_PRIMARY.store(checked, Ordering::SeqCst);
                    if let Err(e) = save_config() { msg_box(&e, "LeShot"); }
                    if !find_hidden().is_null() {
                        if let Err(e) = stop_background().and_then(|_| start_background()) { msg_box(&e, "LeShot"); }
                    }
                }
                ID_PRTSC => {
                    let checked = SendDlgItemMessageW(hwnd, ID_PRTSC as i32, BM_GETCHECK, 0, 0) == BST_CHECKED as isize;
                    USE_PRINTT.store(checked, Ordering::SeqCst);
                    if let Err(e) = save_config() { msg_box(&e, "LeShot"); }
                    if !find_hidden().is_null() {
                        if let Err(e) = stop_background().and_then(|_| start_background()) { msg_box(&e, "LeShot"); }
                    }
                }
                ID_UNINSTALL => {
                    if let Err(e) = do_uninstall(false) { msg_box(&e, "LeShot"); }
                    refresh_settings(hwnd);
                }
                ID_CLOSE => {
                    DestroyWindow(hwnd);
                }
                _ => {}
            }
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}

unsafe fn run_settings() {
    let hinst = GetModuleHandleW(null());
    let class = wide(SETTINGS_CLASS);
    let wc = WNDCLASSW {
        style: 0,
        lpfnWndProc: Some(settings_proc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: hinst,
        hIcon: LoadIconW(null_mut(), IDI_APPLICATION),
        hCursor: LoadCursorW(null_mut(), IDC_ARROW),
        hbrBackground: (COLOR_BTNFACE + 1) as HBRUSH,
        lpszMenuName: null(),
        lpszClassName: class.as_ptr(),
    };
    RegisterClassW(&wc);
    let hwnd = CreateWindowExW(
        0,
        class.as_ptr(),
        wide("LeShot Pengaturan").as_ptr(),
        WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        420,
        330,
        null_mut(),
        null_mut(),
        hinst,
        null(),
    );
    if hwnd.is_null() {
        return;
    }
    SetForegroundWindow(hwnd);
    let mut msg: MSG = std::mem::zeroed();
    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
        if IsDialogMessageW(hwnd, &msg) == 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

pub fn run() -> i32 {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        // GDI+ wajib di-startup sekali seumur proses (upstream WinRust melakukannya di startup).
        // Tanpa ini GdipCreateFromHDC gagal diam-diam: pen/bentuk tercatat tapi tidak ter-render.
        {
            use windows_sys::Win32::Graphics::GdiPlus::{GdiplusStartup, GdiplusStartupInput};
            let (mut gtok, mut gin): (usize, GdiplusStartupInput) = (0, std::mem::zeroed());
            gin.GdiplusVersion = 1;
            GdiplusStartup(&mut gtok, &gin, null_mut());
        }
        let args: Vec<String> = std::env::args().skip(1).collect();
        let arg = args.first().map(|s| s.as_str()).unwrap_or("");
        match arg {
            "--background" => { run_background(); 0 }
            "--install" => match do_install(true) { Ok(()) => 0, Err(e) => { msg_box(&e, "LeShot"); 1 } },
            "--uninstall" => match do_uninstall(true) { Ok(()) => 0, Err(e) => { msg_box(&e, "LeShot"); 1 } },
            "--settings" => { run_settings(); 0 }
            "--stop" => match stop_background() { Ok(_) => 0, Err(e) => { msg_box(&e, "LeShot"); 1 } },
            "--capture" => {
                let h = find_hidden();
                if h.is_null() { crate::clip::start(false, 0); std::thread::sleep(std::time::Duration::from_millis(200)); while crate::clip::running() { std::thread::sleep(std::time::Duration::from_millis(100)); } }
                else { PostMessageW(h, WM_LESHOT_CAPTURE, 0, 0); }
                0
            }
            "--shot" => { let _ = crate::shot::screenshot(); 0 }
            "--edit" => { if let Some(f) = args.get(1) { crate::open_editor(std::path::Path::new(f)); } 0 }
            "--version" => {
                let bg = query_background_version().map(|v| format!(" Background versi {v}.")).unwrap_or_else(|| " Background tidak jalan.".to_string());
                msg_box(&format!("LeShot 0.1.0.{bg}"), "LeShot");
                0
            }
            _ => {
                // Berkas pemasang resmi (LeShot-Setup-0.1.0.exe) langsung memasang saat diklik dua kali.
                let name = current_exe().file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
                if name.contains("setup") && !running_from_install() {
                    match do_install(true) { Ok(()) => 0, Err(e) => { msg_box(&e, "LeShot"); 1 } }
                } else { run_settings(); 0 }
            }
        }
    }
}
}
#[cfg(windows)]
use host::run;
#[cfg(windows)]
pub(crate) use host::wide;
