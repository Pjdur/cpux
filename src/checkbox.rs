//! A simple toggle widget that can be checked or unchecked.

use crate::widget::Widget;
use image::{Rgba, RgbaImage};
use imageproc::drawing::{draw_filled_rect_mut, draw_line_segment_mut};
use imageproc::rect::Rect;
use std::any::Any;

/// A simple checkbox widget.
pub struct Checkbox {
    /// Optional ID for lookup from `AppContext`.
    pub id: Option<String>,
    /// Whether the checkbox is currently checked.
    pub checked: bool,
    /// Bounding rectangle of the checkbox.
    pub rect: Rect,
    /// Background fill color for the box.
    pub bg_color: Rgba<u8>,
    /// Border color around the box.
    pub border_color: Rgba<u8>,
    /// Color used for the checkmark.
    pub check_color: Rgba<u8>,
}

impl Checkbox {
    /// Create a new unchecked checkbox.
    pub fn new() -> Self {
        Self {
            id: None,
            checked: false,
            rect: Rect::at(0, 0).of_size(18, 18),
            bg_color: Rgba([255, 255, 255, 255]),
            border_color: Rgba([0, 0, 0, 255]),
            check_color: Rgba([0, 0, 0, 255]),
        }
    }

    /// Assign an ID so the widget can be fetched with `AppContext::find_widget_mut`.
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Override the default 18x18 size.
    pub fn with_size(mut self, width: u32, height: u32) -> Self {
        self.rect = Rect::at(self.rect.left(), self.rect.top()).of_size(width, height);
        self
    }

    /// Set the initial checked state.
    pub fn with_checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }
}

impl Widget for Checkbox {
    fn set_position(&mut self, x: i32, y: i32) {
        self.rect = Rect::at(x, y).of_size(self.rect.width(), self.rect.height());
    }

    fn draw(&mut self, framebuffer: &mut RgbaImage) {
        draw_filled_rect_mut(framebuffer, self.rect, self.border_color);

        let inner = Rect::at(self.rect.left() + 2, self.rect.top() + 2)
            .of_size(self.rect.width() - 4, self.rect.height() - 4);
        draw_filled_rect_mut(framebuffer, inner, self.bg_color);

        if self.checked {
            let left = self.rect.left();
            let top = self.rect.top();
            let width = self.rect.width() as i32;
            let height = self.rect.height() as i32;

            let start = (left + 4, top + height / 2);
            let bend = (left + width * 2 / 5, top + height * 3 / 4);
            let end = (left + width - 4, top + 4);

            // imageproc draws one-pixel lines, so offset the strokes to make
            // the checkmark about three pixels wide.
            for offset in -1..=1 {
                draw_line_segment_mut(
                    framebuffer,
                    (start.0 as f32, (start.1 + offset) as f32),
                    (bend.0 as f32, (bend.1 + offset) as f32),
                    self.check_color,
                );
                draw_line_segment_mut(
                    framebuffer,
                    (bend.0 as f32, (bend.1 + offset) as f32),
                    (end.0 as f32, (end.1 + offset) as f32),
                    self.check_color,
                );
            }
        }
    }

    fn handle_click(&mut self, x: i32, y: i32) -> Option<String> {
        let r = self.rect;
        if x >= r.left() && x <= r.right() && y >= r.top() && y <= r.bottom() {
            self.checked = !self.checked;
            return self.id.clone();
        }
        None
    }

    fn size(&self) -> (i32, i32) {
        (self.rect.width() as i32, self.rect.height() as i32)
    }

    fn id(&self) -> Option<&str> {
        self.id.as_deref()
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
