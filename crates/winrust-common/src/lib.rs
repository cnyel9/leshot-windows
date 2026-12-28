// Subset winrust-common untuk LeShot, diambil dan disederhanakan dari WinRust
// (HuhDept/WinRust commit 2f8823a0e900e64c2d295ff2504c4416e36c9b4d).
// Lisensi dual MIT OR Apache-2.0, lihat LICENSE-MIT dan LICENSE-APACHE di root repo.
// Perubahan LeShot: hanya style palet gelap, msg, frames, files, launch, proc,
// shortcuts, dan makro t!/tf! yang dipertahankan; bahasa UI dipaksa Inggris
// (label Indonesia ditambah di lapisan LeShot bila perlu).

pub mod style {
    use std::path::Path;

    #[derive(Clone, Copy)]
    pub struct Pal {
        pub bg: u32,
        pub line: u32,
        pub hover: u32,
        pub active: u32,
        pub accent: u32,
        pub text: u32,
        pub dim: u32,
    }

    pub const fn rgb(r: u8, g: u8, b: u8) -> u32 {
        r as u32 | (g as u32) << 8 | (b as u32) << 16
    }

    // Palet "normal" WinRust: graphite dengan biru sistem Apple.
    static PAL: Pal = Pal {
        bg: rgb(22, 22, 24),
        line: rgb(46, 46, 50),
        hover: rgb(36, 36, 40),
        active: rgb(44, 44, 49),
        accent: rgb(10, 132, 255),
        text: rgb(245, 245, 247),
        dim: rgb(142, 142, 147),
    };

    pub fn pal() -> &'static Pal {
        &PAL
    }

    pub fn menus() {}

    pub fn on_accent() -> u32 {
        rgb(255, 255, 255)
    }

    pub fn mix(a: u32, b: u32, t: f32) -> u32 {
        let ch = |s: u32| {
            let (x, y) = (((a >> s) & 0xff) as f32, ((b >> s) & 0xff) as f32);
            (x + (y - x) * t.clamp(0.0, 1.0)).round() as u32
        };
        ch(0) | (ch(8) << 8) | (ch(16) << 16)
    }

    pub fn ui_face() -> &'static str {
        "Segoe UI"
    }

    pub fn icon_face() -> &'static str {
        // Segoe Fluent Icons ada di Win11; Win10 memakai Segoe MDL2 Assets.
        // Cek file font-nya seperti upstream.
        static F: std::sync::OnceLock<&str> = std::sync::OnceLock::new();
        F.get_or_init(|| {
            let windir = std::env::var_os("WINDIR").map(std::path::PathBuf::from).unwrap_or_else(|| "C:\\Windows".into());
            if windir.join("Fonts").join("SegoeIcons.ttf").exists() {
                "Segoe Fluent Icons"
            } else {
                "Segoe MDL2 Assets"
            }
        })
    }

    pub fn write_atomic_bytes(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            if !dir.as_os_str().is_empty() {
                std::fs::create_dir_all(dir)?;
            }
        }
        let tmp = path.with_extension("tmp-leshot");
        std::fs::write(&tmp, bytes)?;
        match std::fs::rename(&tmp, path) {
            Ok(()) => Ok(()),
            Err(e) => {
                let _ = std::fs::remove_file(&tmp);
                // rename di atas file yang ada gagal di sebagian kasus Windows; coba hapus dulu
                let _ = std::fs::remove_file(path);
                std::fs::write(path, bytes).map_err(|_| e)
            }
        }
    }
}

pub mod msg {
    use std::{ptr::null_mut, thread::sleep, time::Duration};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG};

    pub fn next(m: &mut MSG) -> bool {
        for _ in 0..1000 {
            match unsafe { GetMessageW(m, null_mut(), 0, 0) } {
                0 => return false,
                -1 => sleep(Duration::from_millis(10)),
                _ => return true,
            }
        }
        false
    }
}

pub mod frames {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{SetTimer, WM_TIMER};

    /// Animasi overlay: timer periodik sederhana (upstream memakai DwmFlush pacing).
    pub unsafe fn next(hw: HWND, timer: usize) {
        let _ = WM_TIMER;
        SetTimer(hw, timer, 8, None);
    }
}

pub mod files {
    use std::path::Path;

    pub fn add_to_recent(path: &Path) {
        use windows_sys::Win32::UI::Shell::{SHAddToRecentDocs, SHARD_PATHW};
        let wide: Vec<u16> = path.as_os_str().to_string_lossy().encode_utf16().chain([0]).collect();
        unsafe { SHAddToRecentDocs(SHARD_PATHW as u32, wide.as_ptr() as _) };
    }
}

pub mod launch {
    use std::path::{Path, PathBuf};

    pub fn system_program(name: &str) -> PathBuf {
        let windir = std::env::var_os("WINDIR").map(PathBuf::from).unwrap_or_else(|| "C:\\Windows".into());
        windir.join("System32").join(name)
    }

    pub fn executable_args(exe: &Path, args: &[&str]) -> bool {
        std::process::Command::new(exe).args(args).spawn().is_ok()
    }

    pub fn has_session_user_token() -> bool {
        false
    }
}

pub mod proc {
    pub fn elevated() -> bool {
        false
    }
}

pub mod shortcuts {
    pub const MOD_ALT: u32 = 1;
    pub const MOD_CONTROL: u32 = 2;
    pub const MOD_SHIFT: u32 = 4;
    pub const MOD_WIN: u32 = 8;

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub struct Shortcut {
        pub mods: u32,
        pub vk: u32,
    }

    pub const NONE: Shortcut = Shortcut { mods: 0, vk: 0 };

    impl Shortcut {
        pub const fn new(mods: u32, vk: u32) -> Self { Shortcut { mods, vk } }
        pub fn is_none(self) -> bool { self.vk == 0 }
        pub fn matches(self, mods: u32, vk: u32) -> bool { self.vk != 0 && self.mods == mods && self.vk == vk }
    }

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Action {
        BarScreenshot,
        BarSnip,
        BarRecord,
    }

    impl Action {
        pub fn default(self) -> Shortcut {
            match self {
                Action::BarScreenshot => Shortcut::new(0, 0x2C),
                Action::BarSnip => Shortcut::new(MOD_WIN | MOD_SHIFT, 0x53),
                Action::BarRecord => Shortcut::new(MOD_WIN | MOD_SHIFT, 0x52),
            }
        }
    }
}

/// t!("Русский", "English", ar: "...", ...) -> teks Inggris (UI LeShot).
#[macro_export]
macro_rules! t {
    ($ru:expr, $en:expr $(, $lang:ident : $text:expr)* $(,)?) => {
        $en
    };
}

/// tf!("...", "English {x}", ...) -> format! teks Inggris.
#[macro_export]
macro_rules! tf {
    ($ru:expr, $en:expr $(, $lang:ident : $text:expr)* $(,)?) => {
        format!($en)
    };
}
