// Stub LeShot pengganti bar_input WinRust: delta roda mouse dari WPARAM.
pub(crate) fn wheel_notches(_accum: i32, wp: usize) -> i32 {
    let delta = ((wp >> 16) & 0xffff) as u16 as i16 as i32;
    if delta == 0 { 0 } else if delta.abs() >= 120 { delta / 120 } else { delta.signum() }
}
