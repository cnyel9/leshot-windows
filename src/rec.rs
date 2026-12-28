// Mode Video dipotong di LeShot. Stub ini membuat jalur video tidak pernah aktif.
pub(crate) fn running() -> bool {
    false
}
pub(crate) fn stop_text() -> &'static str {
    ""
}
pub(crate) unsafe fn stop() {}
pub(crate) struct Sound {
    pub computer: bool,
    pub mic: bool,
}
pub(crate) unsafe fn start(_rect: (i32, i32, i32, i32), _sound: Sound) {}
pub(crate) mod plan {
    pub(crate) fn grow(rect: (i32, i32, i32, i32), _bounds: (i32, i32, i32, i32)) -> (i32, i32, i32, i32) {
        rect
    }
}
