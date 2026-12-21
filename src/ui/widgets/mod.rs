//! Reusable UI widgets.

pub(crate) mod button;
pub(crate) mod progress_bar;
pub(crate) mod text_input;

use std::time::Duration;

use crate::{backend::WindowEvent, render::Canvas, ui::Colors};

/// Longest gap between two presses that still counts as a double-click.
pub(crate) const DOUBLE_CLICK: Duration = Duration::from_millis(400);

/// Trait for UI widgets.
#[allow(dead_code)]
pub(crate) trait Widget {
    fn width(&self) -> u32;
    fn height(&self) -> u32;
    fn x(&self) -> i32;
    fn y(&self) -> i32;
    fn set_position(&mut self, x: i32, y: i32);
    fn process_event(&mut self, event: &WindowEvent) -> bool;
    fn draw(&self, canvas: &mut Canvas, colors: &Colors);
}

/// Check if a point is within a rectangle.
pub(crate) fn point_in_rect(px: i32, py: i32, x: i32, y: i32, w: u32, h: u32) -> bool {
    px >= x && px < x + w as i32 && py >= y && py < y + h as i32
}

/// Check if a point is within a widget's bounds.
pub(crate) fn point_in_widget(px: i32, py: i32, widget: &impl Widget) -> bool {
    point_in_rect(
        px,
        py,
        widget.x(),
        widget.y(),
        widget.width(),
        widget.height(),
    )
}
