//! Scale dialog implementation for selecting a numeric value with a slider.

use std::time::{Duration, Instant};

use crate::{
    backend::{MouseButton, Window, WindowEvent},
    error::Error,
    render::{Canvas, Font},
    ui::{
        BASE_CORNER_RADIUS, Colors, KEY_END, KEY_ESCAPE, KEY_HOME, KEY_LEFT, KEY_RETURN, KEY_RIGHT,
        button_row_y, ok_cancel_logical_width, open_window, place_ok_cancel,
        widgets::{Widget, button::Button, point_in_rect, point_in_widget},
    },
};

const BASE_PADDING: u32 = 20;
const BASE_SLIDER_HEIGHT: u32 = 8;
const BASE_THUMB_SIZE: u32 = 20;
const BASE_SLIDER_WIDTH: u32 = 300;
const BASE_MIN_WIDTH: u32 = 350;

/// Scale dialog result.
#[derive(Debug, Clone)]
pub enum ScaleResult {
    /// User selected a value and clicked OK.
    Value(i32),
    /// User cancelled the dialog.
    Cancelled,
    /// Dialog was closed.
    Closed,
    /// The --timeout elapsed before the user answered.
    Timeout,
}

impl ScaleResult {
    pub fn exit_code(&self) -> i32 {
        match self {
            ScaleResult::Timeout => 5,
            ScaleResult::Value(_) => 0,
            ScaleResult::Cancelled => 1,
            ScaleResult::Closed => 1,
        }
    }
}

/// Scale dialog builder.
pub struct ScaleBuilder {
    title: String,
    text: String,
    value: i32,
    min_value: i32,
    max_value: i32,
    step: i32,
    hide_value: bool,
    width: Option<u32>,
    height: Option<u32>,
    colors: Option<&'static Colors>,
    ok_label: Option<String>,
    cancel_label: Option<String>,
    timeout: Option<u32>,
}

impl ScaleBuilder {
    pub fn new() -> Self {
        Self {
            title: String::new(),
            text: String::new(),
            value: 0,
            min_value: 0,
            max_value: 100,
            step: 1,
            hide_value: false,
            width: None,
            height: None,
            colors: None,
            ok_label: None,
            cancel_label: None,
            timeout: None,
        }
    }

    pub fn title(mut self, title: &str) -> Self {
        self.title = title.to_string();
        self
    }

    pub fn text(mut self, text: &str) -> Self {
        self.text = text.to_string();
        self
    }

    /// Set the initial value.
    pub fn value(mut self, value: i32) -> Self {
        self.value = value;
        self
    }

    /// Set the minimum value (default: 0).
    pub fn min_value(mut self, min: i32) -> Self {
        self.min_value = min;
        self
    }

    /// Set the maximum value (default: 100).
    pub fn max_value(mut self, max: i32) -> Self {
        self.max_value = max;
        self
    }

    /// Set the step increment (default: 1).
    pub fn step(mut self, step: i32) -> Self {
        self.step = step.max(1);
        self
    }

    /// Hide the value display.
    pub fn hide_value(mut self, hide: bool) -> Self {
        self.hide_value = hide;
        self
    }

    /// Close the dialog on its own after `seconds`, reporting a timeout.
    pub fn timeout(mut self, seconds: u32) -> Self {
        self.timeout = Some(seconds);
        self
    }

    /// Replace the label of the OK button. An empty label keeps the default.
    pub fn ok_label(mut self, label: &str) -> Self {
        self.ok_label = (!label.is_empty()).then(|| label.to_string());
        self
    }

    /// Replace the label of the Cancel button. An empty label keeps the default.
    pub fn cancel_label(mut self, label: &str) -> Self {
        self.cancel_label = (!label.is_empty()).then(|| label.to_string());
        self
    }

    pub fn colors(mut self, colors: &'static Colors) -> Self {
        self.colors = Some(colors);
        self
    }

    pub fn width(mut self, width: u32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn height(mut self, height: u32) -> Self {
        self.height = Some(height);
        self
    }

    pub fn show(self) -> Result<ScaleResult, Error> {
        if self.min_value > self.max_value {
            return Err(Error::InvalidArgument(format!(
                "--min-value ({}) must not exceed --max-value ({})",
                self.min_value, self.max_value
            )));
        }

        let colors = self.colors.unwrap_or_else(|| crate::ui::detect_theme());

        // Clamp initial value to range
        let mut value = self.value.clamp(self.min_value, self.max_value);

        // First pass: calculate LOGICAL dimensions using scale 1.0
        let temp_font = Font::load(1.0);
        let temp_prompt_height = if !self.text.is_empty() {
            temp_font.render(&self.text).finish().height()
        } else {
            0
        };

        let logical_buttons_width = ok_cancel_logical_width(
            &temp_font,
            self.ok_label.as_deref().unwrap_or("OK"),
            self.cancel_label.as_deref().unwrap_or("Cancel"),
        );
        let logical_content_width = BASE_SLIDER_WIDTH.max(logical_buttons_width);
        let calc_width = (logical_content_width + BASE_PADDING * 2).max(BASE_MIN_WIDTH);

        // Height: padding + text + slider area + value display + buttons + padding
        let value_display_height = if self.hide_value { 0 } else { 24 };
        let calc_height = BASE_PADDING * 2
            + temp_prompt_height
            + (if temp_prompt_height > 0 { 16 } else { 0 })
            + BASE_THUMB_SIZE + 16  // Slider area with some margin
            + value_display_height
            + 32 + 16; // Buttons

        drop(temp_font);

        // Use custom dimensions if provided, otherwise use calculated defaults
        let logical_width = self.width.unwrap_or(calc_width) as u16;
        let logical_height = self.height.unwrap_or(calc_height) as u16;

        // Create window with LOGICAL dimensions
        let (mut window, scale, physical_width, physical_height) = open_window(
            &self.title,
            "Scale",
            logical_width as u32,
            logical_height as u32,
        )?;

        // Now create everything at PHYSICAL scale
        let font = Font::load(scale);

        // Scale dimensions for physical rendering
        let padding = (BASE_PADDING as f32 * scale) as u32;
        let slider_height = (BASE_SLIDER_HEIGHT as f32 * scale) as u32;
        let thumb_size = (BASE_THUMB_SIZE as f32 * scale) as u32;
        let slider_width = (BASE_SLIDER_WIDTH as f32 * scale) as u32;

        // Create buttons at physical scale
        let mut ok_button = Button::new(self.ok_label.as_deref().unwrap_or("OK"), &font, scale);
        let mut cancel_button = Button::new(
            self.cancel_label.as_deref().unwrap_or("Cancel"),
            &font,
            scale,
        );

        // Render prompt text at physical scale
        let prompt_canvas = if !self.text.is_empty() {
            Some(font.render(&self.text).with_color(colors.text).finish())
        } else {
            None
        };
        let prompt_height = prompt_canvas.as_ref().map(|c| c.height()).unwrap_or(0);

        // Layout calculation
        let mut y = padding as i32;
        let prompt_y = y;
        if prompt_height > 0 {
            y += prompt_height as i32 + (16.0 * scale) as i32;
        }

        // Slider position (centered horizontally)
        let slider_x = (physical_width - slider_width) as i32 / 2;
        let slider_y = y + (thumb_size as i32 - slider_height as i32) / 2;
        let thumb_y = y;
        y += thumb_size as i32 + (16.0 * scale) as i32;

        // Button positions (right-aligned)
        let button_y = button_row_y(physical_height, padding, scale);
        place_ok_cancel(
            &mut ok_button,
            &mut cancel_button,
            physical_width,
            padding,
            button_y,
            scale,
        );

        // State
        let mut dragging = false;
        let mut thumb_hovered = false;
        let mut cursor_x = 0i32;
        let mut cursor_y = 0i32;

        // Create canvas at PHYSICAL dimensions
        let mut canvas = Canvas::new(physical_width, physical_height);

        // Helper to calculate thumb position from value
        let value_to_thumb_x = |val: i32| -> i32 {
            let range = (self.max_value as i64 - self.min_value as i64) as f32;
            let ratio = if range > 0.0 {
                (val as i64 - self.min_value as i64) as f32 / range
            } else {
                0.0
            };
            slider_x + (ratio * (slider_width - thumb_size) as f32) as i32
        };

        // Helper to calculate value from x position
        let x_to_value = |x: i32| -> i32 {
            let track_start = slider_x + thumb_size as i32 / 2;
            let track_end = slider_x + slider_width as i32 - thumb_size as i32 / 2;
            let track_width = track_end - track_start;

            let ratio = if track_width > 0 {
                ((x - track_start) as f32 / track_width as f32).clamp(0.0, 1.0)
            } else {
                0.0
            };

            ratio_to_value(self.min_value, self.max_value, self.step, ratio)
        };

        // Draw function
        let draw = |canvas: &mut Canvas,
                    colors: &Colors,
                    font: &Font,
                    prompt_canvas: &Option<Canvas>,
                    value: i32,
                    thumb_hovered: bool,
                    dragging: bool,
                    ok_button: &Button,
                    cancel_button: &Button,
                    hide_value: bool,
                    // Layout params
                    padding: u32,
                    slider_x: i32,
                    slider_y: i32,
                    slider_width: u32,
                    slider_height: u32,
                    thumb_y: i32,
                    thumb_size: u32,
                    value_y: i32,
                    prompt_y: i32,
                    physical_width: u32,
                    scale: f32,
                    value_to_thumb_x: &dyn Fn(i32) -> i32| {
            let width = canvas.width() as f32;
            let height = canvas.height() as f32;
            let radius = BASE_CORNER_RADIUS * scale;

            canvas.fill_dialog_bg(
                width,
                height,
                colors.window_bg,
                colors.window_border,
                colors.window_shadow,
                radius,
            );

            // Draw prompt
            if let Some(prompt) = prompt_canvas {
                canvas.draw_canvas(prompt, padding as i32, prompt_y);
            }

            // Draw slider track background
            canvas.fill_rounded_rect(
                slider_x as f32,
                slider_y as f32,
                slider_width as f32,
                slider_height as f32,
                slider_height as f32 / 2.0,
                colors.progress_bg,
            );

            // Draw filled portion of track
            let thumb_x = value_to_thumb_x(value);
            let fill_width = (thumb_x - slider_x + thumb_size as i32 / 2) as f32;
            if fill_width > 0.0 {
                canvas.fill_rounded_rect(
                    slider_x as f32,
                    slider_y as f32,
                    fill_width.min(slider_width as f32),
                    slider_height as f32,
                    slider_height as f32 / 2.0,
                    colors.progress_fill,
                );
            }

            // Draw track border
            canvas.stroke_rounded_rect(
                slider_x as f32,
                slider_y as f32,
                slider_width as f32,
                slider_height as f32,
                slider_height as f32 / 2.0,
                colors.progress_border,
                1.0,
            );

            // Draw thumb
            let thumb_color = if dragging {
                colors.button_pressed
            } else if thumb_hovered {
                colors.button_hover
            } else {
                colors.button
            };
            canvas.fill_rounded_rect(
                thumb_x as f32,
                thumb_y as f32,
                thumb_size as f32,
                thumb_size as f32,
                thumb_size as f32 / 2.0,
                thumb_color,
            );
            canvas.stroke_rounded_rect(
                thumb_x as f32,
                thumb_y as f32,
                thumb_size as f32,
                thumb_size as f32,
                thumb_size as f32 / 2.0,
                colors.button_outline,
                1.0,
            );

            // Draw value display
            if !hide_value {
                let value_text = value.to_string();
                let value_canvas = font.render(&value_text).with_color(colors.text).finish();
                let value_x = (physical_width - value_canvas.width()) as i32 / 2;
                canvas.draw_canvas(&value_canvas, value_x, value_y);
            }

            // Draw buttons
            ok_button.draw_to(canvas, colors, font);
            cancel_button.draw_to(canvas, colors, font);
        };

        // Initial draw
        draw(
            &mut canvas,
            colors,
            &font,
            &prompt_canvas,
            value,
            thumb_hovered,
            dragging,
            &ok_button,
            &cancel_button,
            self.hide_value,
            padding,
            slider_x,
            slider_y,
            slider_width,
            slider_height,
            thumb_y,
            thumb_size,
            y,
            prompt_y,
            physical_width,
            scale,
            &value_to_thumb_x,
        );
        window.set_contents(&canvas)?;
        window.show()?;

        // Event loop
        let mut window_dragging = false;
        let deadline = self
            .timeout
            .map(|secs| Instant::now() + Duration::from_secs(secs as u64));

        let mut queued = None;
        let mut redraw_pending = false;
        loop {
            if let Some(deadline) = deadline
                && Instant::now() >= deadline
            {
                return Ok(ScaleResult::Timeout);
            }

            let event = if let Some(event) = queued.take() {
                event
            } else if deadline.is_some() {
                match window.poll_for_event()? {
                    Some(e) => e,
                    None => {
                        std::thread::sleep(Duration::from_millis(50));
                        continue;
                    }
                }
            } else {
                window.wait_for_event()?
            };
            let mut needs_redraw = false;

            match &event {
                WindowEvent::CloseRequested => return Ok(ScaleResult::Closed),
                WindowEvent::RedrawRequested => needs_redraw = true,
                WindowEvent::CursorMove(pos) => {
                    if window_dragging {
                        let _ = window.start_drag();
                        window_dragging = false;
                    }

                    cursor_x = pos.x as i32;
                    cursor_y = pos.y as i32;

                    // Check thumb hover
                    let thumb_x = value_to_thumb_x(value);
                    let old_hovered = thumb_hovered;
                    thumb_hovered = cursor_x >= thumb_x
                        && cursor_x < thumb_x + thumb_size as i32
                        && cursor_y >= thumb_y
                        && cursor_y < thumb_y + thumb_size as i32;

                    if old_hovered != thumb_hovered {
                        needs_redraw = true;
                    }

                    // Handle dragging
                    if dragging {
                        let new_value = x_to_value(cursor_x);
                        if new_value != value {
                            value = new_value;
                            needs_redraw = true;
                        }
                    }
                }
                WindowEvent::ButtonPress(MouseButton::Left, _) => {
                    // Dragging the background moves the window; dragging the slider or a
                    // button belongs to the dialog
                    window_dragging = !point_in_rect(
                        cursor_x,
                        cursor_y,
                        slider_x,
                        thumb_y,
                        slider_width,
                        thumb_size,
                    ) && !point_in_widget(cursor_x, cursor_y, &ok_button)
                        && !point_in_widget(cursor_x, cursor_y, &cancel_button);

                    let mx = cursor_x;
                    let my = cursor_y;

                    // Check if clicking on thumb
                    let thumb_x = value_to_thumb_x(value);
                    if mx >= thumb_x
                        && mx < thumb_x + thumb_size as i32
                        && my >= thumb_y
                        && my < thumb_y + thumb_size as i32
                    {
                        dragging = true;
                        needs_redraw = true;
                    }
                    // Check if clicking on track
                    else if mx >= slider_x
                        && mx < slider_x + slider_width as i32
                        && my >= slider_y
                        && my < slider_y + slider_height as i32 + thumb_size as i32
                    {
                        let new_value = x_to_value(mx);
                        if new_value != value {
                            value = new_value;
                            needs_redraw = true;
                        }
                        dragging = true;
                    }
                }
                WindowEvent::ButtonRelease(MouseButton::Left, _) => {
                    window_dragging = false;
                    if dragging {
                        dragging = false;
                        needs_redraw = true;
                    }
                }
                WindowEvent::KeyPress(key_event) => {
                    match key_event.keysym {
                        KEY_LEFT => {
                            let new_value = value.saturating_sub(self.step).max(self.min_value);
                            if new_value != value {
                                value = new_value;
                                needs_redraw = true;
                            }
                        }
                        KEY_RIGHT => {
                            let new_value = value.saturating_add(self.step).min(self.max_value);
                            if new_value != value {
                                value = new_value;
                                needs_redraw = true;
                            }
                        }
                        KEY_HOME => {
                            if value != self.min_value {
                                value = self.min_value;
                                needs_redraw = true;
                            }
                        }
                        KEY_END => {
                            if value != self.max_value {
                                value = self.max_value;
                                needs_redraw = true;
                            }
                        }
                        KEY_RETURN => {
                            return Ok(ScaleResult::Value(value));
                        }
                        KEY_ESCAPE => {
                            return Ok(ScaleResult::Cancelled);
                        }
                        _ => {}
                    }
                }
                _ => {}
            }

            needs_redraw |= ok_button.process_event(&event);
            needs_redraw |= cancel_button.process_event(&event);

            if ok_button.was_clicked() {
                return Ok(ScaleResult::Value(value));
            }
            if cancel_button.was_clicked() {
                return Ok(ScaleResult::Cancelled);
            }

            // Batch process pending events
            queued = window.poll_for_event()?;
            redraw_pending |= needs_redraw;
            if redraw_pending && queued.is_none() {
                redraw_pending = false;
                draw(
                    &mut canvas,
                    colors,
                    &font,
                    &prompt_canvas,
                    value,
                    thumb_hovered,
                    dragging,
                    &ok_button,
                    &cancel_button,
                    self.hide_value,
                    padding,
                    slider_x,
                    slider_y,
                    slider_width,
                    slider_height,
                    thumb_y,
                    thumb_size,
                    y,
                    prompt_y,
                    physical_width,
                    scale,
                    &value_to_thumb_x,
                );
                window.set_contents(&canvas)?;
            }
        }
    }
}

impl Default for ScaleBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Maps a 0..=1 slider ratio onto `min..=max`, snapped to `step`.
fn ratio_to_value(min: i32, max: i32, step: i32, ratio: f32) -> i32 {
    let min = min as i64;
    let max = max as i64;
    let step = step.max(1) as i64;
    let raw = min + (ratio.clamp(0.0, 1.0) * (max - min) as f32) as i64;
    let steps = (raw - min) / step;
    (min + steps * step).clamp(min, max) as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        backend::scripted::{first_frame, key, script},
        ui::{KEY_RETURN, KEY_RIGHT},
    };

    #[test]
    fn labels_replace_ok_and_cancel() {
        let plain = first_frame(|| ScaleBuilder::new().show());
        let ok = first_frame(|| ScaleBuilder::new().ok_label("Go").show());
        let cancel = first_frame(|| ScaleBuilder::new().cancel_label("Stop").show());
        let empty = first_frame(|| ScaleBuilder::new().ok_label("").show());
        assert_ne!(plain, ok);
        assert_ne!(plain, cancel);
        assert_eq!(plain, empty);
    }

    #[test]
    fn queued_keys_all_change_the_value() {
        let mut batch = vec![key(KEY_RIGHT); 3];
        batch.push(key(KEY_RETURN));
        script(vec![batch]);
        let result = ScaleBuilder::new().value(0).show().unwrap();
        assert!(matches!(result, ScaleResult::Value(3)));
    }

    #[test]
    fn ratio_to_value_endpoints() {
        assert_eq!(ratio_to_value(0, 100, 1, 0.0), 0);
        assert_eq!(ratio_to_value(0, 100, 1, 1.0), 100);
        assert_eq!(ratio_to_value(0, 100, 1, 0.5), 50);
    }

    #[test]
    fn ratio_to_value_snaps_to_step() {
        assert_eq!(ratio_to_value(0, 100, 10, 0.27), 20);
        assert_eq!(ratio_to_value(0, 100, 30, 1.0), 90);
    }

    #[test]
    fn ratio_to_value_extreme_range_does_not_overflow() {
        assert_eq!(ratio_to_value(i32::MIN, i32::MAX, 1, 0.0), i32::MIN);
        assert_eq!(ratio_to_value(i32::MIN, i32::MAX, 1, 1.0), i32::MAX);
        assert_eq!(ratio_to_value(i32::MIN, i32::MAX, 1, 0.5), 0);
        assert_eq!(ratio_to_value(5, 5, 1, 0.5), 5);
    }
}
