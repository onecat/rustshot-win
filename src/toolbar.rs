//! Shared geometry for toolbar painting, hover, and clicks in physical pixels.
use crate::geometry::{Point, Rect};

const FULL_WIDTH: i32 = 640;
const FULL_HEIGHT: i32 = 68;
const COMPACT_WIDTH: i32 = 512;
const COMPACT_HEIGHT: i32 = 54;
const GROUP_GAP: i32 = 16;
pub const SAVE_ACTION: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glyph {
    Rectangle, Ellipse, Arrow, Pen, Mosaic, Text, Undo, Save, Cancel, Finish,
}

#[derive(Clone, Copy, Debug)]
pub struct Item {
    pub glyph: Glyph,
    pub label: &'static str,
    pub action: usize,
}

pub const ITEMS: [Item; 10] = [
    Item { glyph: Glyph::Rectangle, label: "矩形", action: 2 },
    Item { glyph: Glyph::Ellipse, label: "椭圆", action: 3 },
    Item { glyph: Glyph::Arrow, label: "箭头", action: 4 },
    Item { glyph: Glyph::Pen, label: "画笔", action: 5 },
    Item { glyph: Glyph::Mosaic, label: "马赛克", action: 7 },
    Item { glyph: Glyph::Text, label: "文字", action: 6 },
    Item { glyph: Glyph::Undo, label: "撤销 Ctrl+Z", action: 8 },
    Item { glyph: Glyph::Save, label: "保存并完成", action: SAVE_ACTION },
    Item { glyph: Glyph::Cancel, label: "取消 Esc", action: 11 },
    Item { glyph: Glyph::Finish, label: "完成 Enter", action: 10 },
];

// Slot indices where a new group starts.
pub const SEPARATORS: [usize; 2] = [6, 8];

pub fn is_compact(bounds: Rect) -> bool {
    bounds.width() < 1050
}

pub fn rect_for(selection: Rect, bounds: Rect) -> Rect {
    let small = is_compact(bounds);
    let standard_w = if small { COMPACT_WIDTH } else { FULL_WIDTH };
    let standard_h = if small { COMPACT_HEIGHT } else { FULL_HEIGHT };
    let width = standard_w.min(bounds.width().max(1));
    let height = standard_h.min(bounds.height().max(1));
    let x = selection.left.saturating_add((selection.width() - width) / 2)
        .clamp(bounds.left, bounds.right.saturating_sub(width));
    let gap = if small { 4 } else { 12 };
    let below = selection.bottom.saturating_add(gap);
    let y = if below.saturating_add(height) <= bounds.bottom {
        below
    } else {
        selection.top.saturating_sub(height.saturating_add(8))
            .clamp(bounds.top, bounds.bottom.saturating_sub(height))
    };
    Rect { left: x, top: y, right: x + width, bottom: y + height }
}

pub fn slot_rect(bar: Rect, slot: usize) -> Option<Rect> {
    if bar.is_empty() || slot >= ITEMS.len() { return None; }
    let (standard_width, cell_width) = if bar.height() <= COMPACT_HEIGHT {
        (COMPACT_WIDTH, 44)
    } else {
        (FULL_WIDTH, 56)
    };
    let padding = (standard_width - cell_width * ITEMS.len() as i32
        - GROUP_GAP * SEPARATORS.len() as i32) / 2;
    let preceding_gaps = SEPARATORS.iter().filter(|&&index| index <= slot).count() as i32;
    let offset = padding + slot as i32 * cell_width + preceding_gaps * GROUP_GAP;
    let scale = |x: i32| (i64::from(x) * i64::from(bar.width()) / i64::from(standard_width)) as i32;
    let left = bar.left + scale(offset);
    let right = bar.left + scale(offset + cell_width);
    let inset = if bar.height() > 16 { 3 } else { 0 };
    let top = bar.top + inset;
    let bottom = bar.bottom - inset;
    (right > left && bottom > top).then_some(Rect { left, top, right, bottom })
}

pub fn slot_at(bar: Rect, point: Point) -> Option<usize> {
    if !bar.contains(point) { return None; }
    (0..ITEMS.len()).find(|&slot| slot_rect(bar, slot).is_some_and(|r| r.contains(point)))
}

// Secondary palette appears only for an active drawing/text tool.
// Returns a palette action: 30–34 = preset color, 35–37 = line 2/4/7 px.
pub const PALETTE_COLORS: usize = 5;
pub const PALETTE_OPTIONS: usize = 8;
pub fn palette_rect(bar: Rect, bounds: Rect) -> Rect {
    let width = 326.min(bounds.width().max(1));
    let height = 42.min(bounds.height().max(1));
    let left = bar.right.saturating_sub(width)
        .clamp(bounds.left, bounds.right.saturating_sub(width));
    let below = bar.bottom.saturating_add(6);
    let top = if below.saturating_add(height) <= bounds.bottom {
        below
    } else {
        bar.top.saturating_sub(height + 6).clamp(bounds.top, bounds.bottom - height)
    };
    Rect { left, top, right:left+width, bottom:top+height }
}
pub fn palette_hit(bar: Rect, bounds: Rect, p: Point) -> Option<usize> {
    let r=palette_rect(bar,bounds);
    if !r.contains(p) { return None; }
    let cell = ((p.x - r.left) as i64 * PALETTE_OPTIONS as i64 / r.width() as i64) as usize;
    (cell < PALETTE_OPTIONS).then_some(cell)
}

pub fn action_at(bar: Rect, point: Point) -> Option<usize> {
    slot_at(bar, point).map(|slot| ITEMS[slot].action)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn desktop(width: i32) -> Rect {
        Rect { left: -100, top: 0, right: width - 100, bottom: 1000 }
    }

    #[test]
    fn full_layout_contains_only_working_actions() {
        let bounds = desktop(1920);
        let sel = Rect { left: 100, top: 40, right: 1000, bottom: 500 };
        let bar = rect_for(sel, bounds);
        assert_eq!((bar.width(), bar.height(), bar.top), (640, 68, 512));
        assert_eq!(ITEMS.map(|item| item.glyph), [
            Glyph::Rectangle, Glyph::Ellipse, Glyph::Arrow, Glyph::Pen, Glyph::Mosaic,
            Glyph::Text, Glyph::Undo, Glyph::Save, Glyph::Cancel, Glyph::Finish,
        ]);
        for (i, item) in ITEMS.iter().enumerate() {
            let cell = slot_rect(bar, i).unwrap();
            let mid = Point { x: (cell.left+cell.right)/2, y: (cell.top+cell.bottom)/2 };
            assert_eq!(slot_at(bar, mid), Some(i));
            assert_eq!(action_at(bar, mid), Some(item.action));
        }
        assert_eq!(action_at(bar, Point { x: bar.left + 1, y: bar.top + 10 }), None);
        assert!(slot_rect(bar, ITEMS.len()).is_none());
    }

    #[test]
    fn compact_layout_retains_all_actions() {
        let bounds = desktop(638);
        let sel = Rect { left: 20, top: 30, right: 505, bottom: 334 };
        let bar = rect_for(sel, bounds);
        assert_eq!(bar.width(), 512);
        assert_eq!(bar.height(), 54);
        assert_eq!(bar.top, 338);
        for (i, item) in ITEMS.iter().enumerate() {
            let rect = slot_rect(bar, i).unwrap();
            let center = Point { x: (rect.left+rect.right)/2, y: (rect.top+rect.bottom)/2 };
            assert_eq!(action_at(bar, center), Some(item.action));
        }
    }

    #[test]
    fn separator_gaps_have_no_action_in_either_layout() {
        for width in [638, 1920] {
            let bar = rect_for(Rect { left: 10, top: 0, right: 520, bottom: 300 }, desktop(width));
            for after_gap in SEPARATORS {
                let before = slot_rect(bar, after_gap - 1).unwrap();
                let after = slot_rect(bar, after_gap).unwrap();
                assert!(after.left > before.right);
                let gap = Point { x: (before.right + after.left) / 2, y: (bar.top + bar.bottom) / 2 };
                assert_eq!(slot_at(bar, gap), None);
                assert_eq!(action_at(bar, gap), None);
            }
        }
    }

    #[test]
    fn negative_coordinates_and_above_screen_bottom() {
        let bounds = Rect { left: -1920, top: -300, right: 2560, bottom: 1080 };
        let selected = Rect { left: -1200, top: 900, right: -400, bottom: 1060 };
        let bar = rect_for(selected, bounds);
        assert!(bar.top < selected.top);
        assert!(bar.left >= bounds.left && bar.right <= bounds.right);
    }

    #[test]
    fn tiny_desktop_still_keeps_hit_rectangles_bounded() {
        let bounds = Rect { left: -90, top: -30, right: 90, bottom: 70 };
        let selected = Rect { left: -85, top: -20, right: 80, bottom: 25 };
        let bar = rect_for(selected, bounds);
        assert_eq!(bar.width(), 180);
        for i in 0..ITEMS.len() {
            let item = slot_rect(bar, i).unwrap();
            assert!(item.left >= bounds.left && item.right <= bounds.right);
        }
    }
    #[test]
    fn enlarged_toolbar_retains_hit_targets_on_screen_edges() {
        let bounds = desktop(1920);
        let selection = Rect { left: 1150, top: 100, right: 1800, bottom: 980 };
        let bar = rect_for(selection, bounds);
        assert_eq!((bar.width(), bar.height()), (640, 68));
        assert!(bar.left >= bounds.left && bar.right <= bounds.right);
        assert!(bar.top < selection.top || bar.bottom <= bounds.bottom);
        for (index, item) in ITEMS.iter().enumerate() {
            let hit = slot_rect(bar, index).unwrap();
            assert!(hit.width() >= 51, "icon hit target should grow with the bar");
            assert!(hit.left >= bar.left && hit.right <= bar.right);
            let center = Point { x: (hit.left + hit.right) / 2, y: (hit.top + hit.bottom) / 2 };
            assert_eq!(action_at(bar, center), Some(item.action));
        }
    }

    #[test]
    fn palette_items_work_at_virtual_desktop_edges() {
        let bounds = Rect {left:-1400, top:-500, right:1920, bottom:1080};
        let selection=Rect {left:-1300, top:200, right:-300, bottom:1060};
        let bar=rect_for(selection,bounds);
        let palette=palette_rect(bar,bounds);
        assert!(palette.left >= bounds.left);
        assert!(palette.right <= bounds.right);
        for slot in 0..PALETTE_OPTIONS {
            let center=Point {
                x:palette.left + ((slot as i32 * 2 + 1)*palette.width())/(2*PALETTE_OPTIONS as i32),
                y:palette.top + palette.height()/2,
            };
            assert_eq!(palette_hit(bar,bounds,center), Some(slot));
        }
    }

}
