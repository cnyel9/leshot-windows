// LeShot: diambil dari WinRust HuhDept/WinRust commit 2f8823a0e900e64c2d295ff2504c4416e36c9b4d, MIT OR Apache-2.0. Diubah untuk LeShot: host tanpa tray, Video/Upload dipotong, label Indonesia. Lihat NOTICE.
//! Each pin owns its bitmap on its own message loop. Global actions send messages only.
use super::*;
use crate::wide;
use super::frame;

static WINDOWS: Mutex<Vec<usize>> = Mutex::new(Vec::new());
const SHOW: u32 = WM_APP + 1;
const PASS: u32 = WM_APP + 2;


mod actions;
mod edit;
mod window;

pub(crate) use actions::{global};
pub(in crate::clip) use window::spawn_long;
pub(in crate::clip) use window::{spawn_pinned_window};
#[cfg(test)]
use actions::{scaled};

#[cfg(test)]
mod tests {
    #[test]
    fn zoom_preserves_aspect_and_thin_images() {
        assert_eq!(super::scaled(640, 360, 0.2), (128, 72));
        assert_eq!(super::scaled(3000, 1, 0.1), (300, 1));
    }
}
