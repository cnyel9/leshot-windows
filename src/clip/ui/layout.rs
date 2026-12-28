// LeShot: diambil dari WinRust HuhDept/WinRust commit 2f8823a0e900e64c2d295ff2504c4416e36c9b4d, MIT OR Apache-2.0. Diubah untuk LeShot: host tanpa tray, Video/Upload dipotong, label Indonesia. Lihat NOTICE.
use super::*;
use crate::shotup::Expiry;
fn px(v: i32, scale: f32) -> i32 {
    ((v as f32) * scale.max(1.0)).round() as i32
}

/// Ease-out cubic progress in `0.0..=1.0`.
pub(crate) fn ease_out_cubic(t: f32) -> f32 {
    let inv = 1.0 - t.clamp(0.0, 1.0);
    1.0 - inv * inv * inv
}

/// Ease-out cubic slide offset from `dist` down to `0` over `duration_ms`.
pub(crate) fn anim_offset(elapsed_ms: f32, duration_ms: f32, dist: i32) -> i32 {
    let e = ease_out_cubic(elapsed_ms / duration_ms.max(1.0));
    ((dist as f32) * (1.0 - e)).round() as i32
}

/// Interpolates between two rectangles using cubic ease-out (`t` in `0.0..=1.0`) in sub-pixel coordinates.
pub(crate) fn lerp_rect(a: Rect, b: Rect, t: f32) -> RectF {
    let e = ease_out_cubic(t);
    let mix = |x: i32, y: i32| x as f32 + (y - x) as f32 * e;
    RectF { left: mix(a.left, b.left), top: mix(a.top, b.top), right: mix(a.right, b.right), bottom: mix(a.bottom, b.bottom) }
}

/// Windows 11-style bottom accent indicator bar between `from` and `to` in sub-pixel coordinates.
/// `t` (0..=1) drives horizontal glide with mid-flight stretch (or appear/disappear);
/// `width_scale` (e.g. 0.55 while pressed, 1.0 resting) scales the bar width.
pub(crate) fn indicator_rect(from: Option<Rect>, to: Option<Rect>, t: f32, width_scale: f32, scale: f32) -> Option<RectF> {
    let t = t.clamp(0.0, 1.0);
    let e = ease_out_cubic(t);
    let slot_w = to.or(from).map_or(80.0, |r| r.w() as f32);
    let base_w = (if slot_w <= 36.0 * scale { 12.0 } else { 18.0 }) * scale * width_scale.clamp(0.0, 1.5);
    let ih = (3.0 * scale).max(2.0);
    let inset = (2.0 * scale).max(2.0);

    let (cx, bottom, w) = match (from, to) {
        (Some(a), Some(b)) => {
            let acx = (a.left + a.right) as f32 * 0.5;
            let bcx = (b.left + b.right) as f32 * 0.5;
            let cx = acx + (bcx - acx) * e;
            let bottom = a.bottom as f32 + (b.bottom - a.bottom) as f32 * e;
            let stretch = if a != b { (std::f32::consts::PI * t).sin() * 10.0 * scale } else { 0.0 };
            (cx, bottom, base_w + stretch)
        }
        (None, Some(b)) => ((b.left + b.right) as f32 * 0.5, b.bottom as f32, base_w * e),
        (Some(a), None) => ((a.left + a.right) as f32 * 0.5, a.bottom as f32, base_w * (1.0 - e)),
        (None, None) => return None,
    };

    if w < 1.5 {
        return None;
    }
    let left = cx - w * 0.5;
    let bot = bottom - inset;
    Some(RectF { left, top: bot - ih, right: left + w, bottom: bot })
}

/// Top capture pill bar centered near the top edge of `primary`: Photo | Video, Region | Window | Full, Close.
pub(crate) fn top_bar_layout(primary: Rect, scale: f32) -> TopBarLayout {
    let pad = px(4, scale);
    let gap = px(2, scale);
    let sep = px(8, scale);
    let btn_h = px(28, scale);
    let specs = [
                (TopAction::Mode(Mode::Region), px(78, scale), false),
        (TopAction::Mode(Mode::Window), px(82, scale), false),
        (TopAction::Mode(Mode::Full), px(60, scale), true),
        (TopAction::Close, px(28, scale), false),
    ];
    let total_w = pad * 2 + specs.iter().map(|s| s.1).sum::<i32>() + gap * 2 + sep;
    let total_h = pad * 2 + btn_h;
    let left = primary.left + (primary.w() - total_w) / 2;
    let top = primary.top + px(14, scale);
    let bar = Rect { left, top, right: left + total_w, bottom: top + total_h };

    let mut x = left + pad;
    let y = top + pad;
    let mut items = [(TopAction::Close, Rect::default()); 4];
    let mut seps = [0; 2];
    let mut sep_i = 0;
    for (item, (act, w, has_sep)) in items.iter_mut().zip(specs) {
        let r = Rect { left: x, top: y, right: x + w, bottom: y + btn_h };
        *item = (act, r);
        if has_sep {
            seps[sep_i] = r.right + sep / 2;
            sep_i += 1;
        }
        x = r.right + if has_sep { sep } else { gap };
    }
    TopBarLayout { bar, items, seps }
}

/// Visible tools inside a grouped dropdown, respecting the user's saved toolbar visibility/order.
pub(crate) fn group_tools(group: ToolGroup, order: &[(SelAction, bool)]) -> Vec<Tool> {
    let mut tools: Vec<Tool> = group.tools().iter().copied()
        .filter(|&t| !order.contains(&(SelAction::Tool(t), false)))
        .collect();
    if !order.is_empty() {
        tools.sort_by_key(|&t| order.iter().position(|p| p.0 == SelAction::Tool(t)).unwrap_or(order.len()));
    }
    tools
}

/// Floating selection action bar, kecil, fitur penting saja, tanpa dropdown grup.
/// Pilih Pen Kotak Elips Panah Teks Sensor | Urungkan Batal | Salin Simpan (Salin/Simpan berlabel teks).
/// Sensor = Tool::Blur mosaic piksel asli WinRust (default privacy upstream,
/// privacy_tool: Tool::Blur), bukan Redact acak abu-abu yang hasilnya tidak sesuai.
/// Urutan tetap, tidak dipengaruhi file urutan lama, Undo selalu tampil supaya tombol tidak bergeser.
/// Posisi: bawah pilihan, lalu atas, lalu samping kanan/kiri, terakhir di dalam pilihan (layar penuh).
pub(crate) fn selection_layout(
    sel: Rect, bounds: Rect, top_bar: Rect, video: bool, _has_undo: bool, scale: f32, _order: &[(SelAction, bool)],
) -> SelBarLayout {
    let pad = px(4, scale);
    let gap = px(2, scale);
    let sep = px(8, scale);
    let btn_h = px(26, scale);
    let icon_w = px(26, scale);
    let mut specs: Vec<(SelAction, i32, bool)> = Vec::with_capacity(11);
    if !video {
        for act in [
            SelAction::Select,
            SelAction::Tool(Tool::Pen),
            SelAction::Tool(Tool::Rect),
            SelAction::Tool(Tool::Ellipse),
            SelAction::Tool(Tool::Arrow),
            SelAction::Tool(Tool::Text),
            SelAction::Tool(Tool::Blur),
        ] {
            specs.push((act, icon_w, act == SelAction::Tool(Tool::Blur)));
        }
        specs.push((SelAction::Undo, icon_w, false));
        specs.push((SelAction::Clear, icon_w, true));
        specs.push((SelAction::Copy, px(60, scale), false));
        specs.push((SelAction::Save, px(68, scale), false));
    } else {
        specs.push((SelAction::Clear, icon_w, false));
    }

    let mut inner_w = 0;
    for (i, &(_, w, has_sep)) in specs.iter().enumerate() {
        inner_w += w;
        if i + 1 < specs.len() {
            inner_w += if has_sep { sep } else { gap };
        }
    }
    let total_w = pad * 2 + inner_w;
    let total_h = pad * 2 + btn_h;
    let margin = px(8, scale);

    let max_left = (bounds.right - total_w - margin).max(bounds.left + margin);
    let clamp_left = |x: i32| x.clamp(bounds.left + margin, max_left);
    let max_top = (bounds.bottom - total_h - margin).max(bounds.top + margin);
    let clamp_top = |y: i32| y.clamp(bounds.top + margin, max_top);
    let below = sel.bottom + margin;
    let above_y = sel.top - total_h - margin;
    let right_x = sel.right + margin;
    let left_x = sel.left - total_w - margin;
    let (left, top, above) = if below + total_h <= bounds.bottom - margin {
        (clamp_left(sel.right - total_w), below, false)
    } else if above_y >= top_bar.bottom + margin && above_y >= bounds.top + margin {
        (clamp_left(sel.right - total_w), above_y, true)
    } else if right_x + total_w <= bounds.right - margin {
        (right_x, clamp_top(sel.top), false)
    } else if left_x >= bounds.left + margin {
        (left_x, clamp_top(sel.top), false)
    } else {
        // Pilihan layar penuh: satu-satunya kasus bar di dalam pilihan, pojok kanan bawah.
        (clamp_left(sel.right - total_w - margin), clamp_top(sel.bottom - total_h - margin), false)
    };
    let bar = Rect { left, top, right: left + total_w, bottom: top + total_h };

    let mut x = left + pad;
    let y = top + pad;
    let mut items = Vec::with_capacity(specs.len());
    let mut seps = [0; 2];
    let mut sep_i = 0;
    for (act, w, has_sep) in specs {
        let r = Rect { left: x, top: y, right: x + w, bottom: y + btn_h };
        items.push((act, r));
        if has_sep && sep_i < seps.len() {
            seps[sep_i] = r.right + sep / 2;
            sep_i += 1;
        }
        x = r.right + if has_sep { sep } else { gap };
    }
    SelBarLayout { bar, items, seps, above }
}

/// The upload button's dropdown: a row for each expiry, below the toolbar (above when there is no room).
#[derive(Clone, Copy, Debug)]
pub(crate) struct UploadMenuLayout {
    pub menu: Rect,
    pub items: [(Expiry, Rect); 4],
}

pub(crate) fn upload_menu_layout(anchor: Rect, bounds: Rect, scale: f32) -> UploadMenuLayout {
    let pad = px(6, scale);
    let gap = px(2, scale);
    let item_h = px(32, scale);
    let w = px(160, scale);
    let h = pad * 2 + item_h * 4 + gap * 3;
    let margin = px(4, scale);
    let menu_gap = px(8, scale);
    let max_left = (bounds.right - w - margin).max(bounds.left + margin);
    let left = (anchor.right - w).clamp(bounds.left + margin, max_left);
    let below = anchor.bottom + menu_gap;
    let above = anchor.top - menu_gap - h;
    let top = if below + h <= bounds.bottom - margin {
        below
    } else if above >= bounds.top + margin {
        above
    } else {
        below.clamp(bounds.top + margin, (bounds.bottom - h - margin).max(bounds.top + margin))
    };
    let menu = Rect { left, top, right: left + w, bottom: top + h };
    let mut items = [(Expiry::H1, Rect::default()); 4];
    let mut y = top + pad;
    for (i, e) in Expiry::ALL.into_iter().enumerate() {
        let r = Rect { left: left + pad, top: y, right: left + w - pad, bottom: y + item_h };
        items[i] = (e, r);
        y = r.bottom + gap;
    }
    UploadMenuLayout { menu, items }
}

/// Position and dynamic width of the `W × H` size tag.
/// Prefers outside the selection (above, then below, then right/left), falling back inside only for full-screen captures.
pub(crate) fn dim_chip_rect(sel: Rect, bounds: Rect, top_bar: Rect, scale: f32) -> Rect {
    let digits = sel.w().to_string().len() + sel.h().to_string().len();
    let w = px(((digits as i32 + 3) * 8 + 20).max(86), scale);
    let h = px(24, scale);
    let margin = px(8, scale);
    let max_left = (bounds.right - w - margin).max(bounds.left + margin);
    let max_top = (bounds.bottom - h - margin).max(bounds.top + margin);
    let left = sel.left.clamp(bounds.left + margin, max_left);
    let tb_pad = Rect { left: top_bar.left - margin, top: top_bar.top - margin, right: top_bar.right + margin, bottom: top_bar.bottom + margin };

    // 1. Outside above
    let above = Rect { left, top: sel.top - h - margin, right: left + w, bottom: sel.top - margin };
    if above.top >= bounds.top + margin && !above.intersects(tb_pad) {
        return above;
    }
    // 2. Outside below
    let below = Rect { left, top: sel.bottom + margin, right: left + w, bottom: sel.bottom + margin + h };
    if below.bottom <= bounds.bottom - margin && !below.intersects(tb_pad) {
        return below;
    }
    // 3. Outside right or left (for tall windows spanning top to bottom)
    let side_top = (sel.top + margin).clamp(bounds.top + margin, max_top);
    let right_out = Rect { left: sel.right + margin, top: side_top, right: sel.right + margin + w, bottom: side_top + h };
    if right_out.right <= bounds.right - margin && !right_out.intersects(tb_pad) {
        return right_out;
    }
    let left_out = Rect { left: sel.left - w - margin, top: side_top, right: sel.left - margin, bottom: side_top + h };
    if left_out.left >= bounds.left + margin && !left_out.intersects(tb_pad) {
        return left_out;
    }
    // 4. Inside top-left corner (full-screen or edge-to-edge capture)
    let in_left = (sel.left + margin).clamp(bounds.left + margin, max_left);
    let mut in_top = (sel.top + margin).clamp(bounds.top + margin, max_top);
    let inside = Rect { left: in_left, top: in_top, right: in_left + w, bottom: in_top + h };
    if inside.intersects(tb_pad) {
        in_top = (top_bar.bottom + margin).min(max_top);
    }
    Rect { left: in_left, top: in_top, right: in_left + w, bottom: in_top + h }
}
