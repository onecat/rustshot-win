//! Coordinate mapping between a locked physical-pixel crop and its centered editor.
use crate::geometry::{Point, Rect};

#[derive(Clone, Copy, Debug)]
pub struct ControlBounds {
    pub rect: Rect,
    pub container: bool,
}

#[derive(Default)]
pub struct HoverPreview {
    candidates: Vec<Rect>,
    index: usize,
}

impl HoverPreview {
    pub fn current(&self) -> Option<Rect> {
        self.candidates.get(self.index).copied()
    }

    pub fn update(&mut self, window: Option<(Rect, &[ControlBounds])>, point: Point) -> bool {
        let mut candidates = Vec::new();
        if let Some((root, controls)) = window {
            let mut matching: Vec<_> = controls.iter()
                .filter_map(|control| {
                    let rect = control.rect.intersection(root)?;
                    (rect != root && rect.contains(point)).then_some((rect, control.container))
                })
                .collect();
            matching.sort_unstable_by_key(|(rect, container)| {
                (!container, i64::from(rect.width()) * i64::from(rect.height()),
                    rect.left, rect.top, rect.right, rect.bottom)
            });
            for (rect, _) in matching {
                if !candidates.contains(&rect) {
                    candidates.push(rect);
                }
            }
            candidates.push(root);
        }
        let previous = self.current();
        if self.candidates != candidates {
            self.candidates = candidates;
            self.index = 0;
        }
        self.current() != previous
    }

    pub fn next(&mut self) -> bool {
        if self.candidates.len() < 2 {
            return false;
        }
        self.index = (self.index + 1) % self.candidates.len();
        true
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EditView {
    pub crop: Rect,
    pub image: Rect,
    pub monitor: Rect,
}

impl EditView {
    pub fn new(crop: Rect, monitor: Rect) -> Self {
        let available_width = (monitor.width() - 32).max(1);
        // Reserve room for the toolbar and palette while keeping the image centered.
        let available_height = (monitor.height() - 272).max(1);
        let scale = 1.0_f64
            .min(f64::from(available_width) / f64::from(crop.width()))
            .min(f64::from(available_height) / f64::from(crop.height()));
        let width = (f64::from(crop.width()) * scale).round().max(1.0) as i32;
        let height = (f64::from(crop.height()) * scale).round().max(1.0) as i32;
        let left = monitor.left + (monitor.width() - width) / 2;
        let top = monitor.top + (monitor.height() - height) / 2;
        Self {
            crop,
            image: Rect { left, top, right: left + width, bottom: top + height },
            monitor,
        }
    }

    pub fn crop_point(self, point: Point) -> Point {
        let x = point.x.clamp(self.image.left, self.image.right) - self.image.left;
        let y = point.y.clamp(self.image.top, self.image.bottom) - self.image.top;
        Point {
            x: self.crop.left + (i64::from(x) * i64::from(self.crop.width()) / i64::from(self.image.width())) as i32,
            y: self.crop.top + (i64::from(y) * i64::from(self.crop.height()) / i64::from(self.image.height())) as i32,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hover_prefers_container_and_cycles_unique_controls_and_window() {
        let root = Rect { left: -100, top: -40, right: 100, bottom: 160 };
        let pane = Rect { left: -100, top: 0, right: 75, bottom: 130 };
        let button = Rect { left: -50, top: 10, right: -20, bottom: 35 };
        let point = Point { x: -40, y: 20 };
        let controls = [
            ControlBounds { rect: button, container: false },
            ControlBounds { rect: Rect { left: -110, ..pane }, container: true },
            ControlBounds { rect: pane, container: false },
            ControlBounds { rect: root, container: true },
        ];

        let mut hover = HoverPreview::default();
        assert!(hover.update(Some((root, &controls)), point));
        assert_eq!(hover.current(), Some(pane));
        assert!(hover.next());
        assert_eq!(hover.current(), Some(button));
        assert!(!hover.update(Some((root, &controls)), Point { x: -39, ..point }));
        assert_eq!(hover.current(), Some(button));
        assert!(hover.next());
        assert_eq!(hover.current(), Some(root));

        assert!(!hover.update(Some((root, &[])), point));
        assert!(!hover.next());
        assert!(hover.update(None, point));
        assert_eq!(hover.current(), None);
    }

    #[test]
    fn centers_small_crop_at_native_size_on_offset_monitor() {
        let crop = Rect { left: -200, top: 10, right: 0, bottom: 110 };
        let monitor = Rect { left: -1920, top: -100, right: 0, bottom: 980 };
        let view = EditView::new(crop, monitor);
        assert_eq!(view.image, Rect { left: -1060, top: 390, right: -860, bottom: 490 });
        assert_eq!(view.crop_point(Point { x: -1000, y: 420 }), Point { x: -140, y: 40 });
        assert_eq!(view.crop, crop);
    }

    #[test]
    fn scales_large_crop_and_maps_annotations_back_to_full_resolution() {
        let crop = Rect { left: -1200, top: -100, right: 1200, bottom: 1100 };
        let monitor = Rect { left: 0, top: 0, right: 1200, bottom: 872 };
        let view = EditView::new(crop, monitor);
        assert_eq!(view.image, Rect { left: 16, top: 144, right: 1184, bottom: 728 });
        assert_eq!(view.crop_point(Point { x: 600, y: 436 }), Point { x: 0, y: 500 });
        assert_eq!(view.crop_point(Point { x: 2400, y: 1200 }), Point { x: 1200, y: 1100 });
        assert_eq!(view.crop, crop);
    }
}
