//! Entry dialog implementation for text input.

use std::time::{Duration, Instant};

use crate::{
    backend::{CursorShape, Window, WindowEvent},
    error::Error,
    render::{Canvas, Font},
    ui::{
        BASE_BUTTON_HEIGHT, BASE_BUTTON_SPACING, BASE_CORNER_RADIUS, Colors, KEY_ESCAPE,
        ok_cancel_logical_width, open_window, place_ok_cancel,
        widgets::{Widget, button::Button, point_in_rect, point_in_widget, text_input::TextInput},
    },
};

const BASE_PADDING: u32 = 20;
const BASE_INPUT_WIDTH: u32 = 300;

/// Entry dialog result.
#[derive(Debug, Clone)]
pub enum EntryResult {
    /// User entered text and clicked OK.
    Text(String),
    /// User cancelled the dialog.
    Cancelled,
    /// Dialog was closed.
    Closed,
    /// The --timeout elapsed before the user answered.
    Timeout,
}

impl EntryResult {
    pub fn exit_code(&self) -> i32 {
        match self {
            EntryResult::Timeout => 5,
            EntryResult::Text(_) => 0,
            EntryResult::Cancelled => 1,
            EntryResult::Closed => 1,
        }
    }
}

/// Entry dialog builder.
pub struct EntryBuilder {
    title: String,
    text: String,
    entry_text: String,
    hide_text: bool,
    width: Option<u32>,
    height: Option<u32>,
    colors: Option<&'static Colors>,
    ok_label: Option<String>,
    cancel_label: Option<String>,
    timeout: Option<u32>,
}

impl EntryBuilder {
    pub fn new() -> Self {
        Self {
            title: String::new(),
            text: String::new(),
            entry_text: String::new(),
            hide_text: false,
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

    pub fn entry_text(mut self, entry_text: &str) -> Self {
        self.entry_text = entry_text.to_string();
        self
    }

    pub fn hide_text(mut self, hide: bool) -> Self {
        self.hide_text = hide;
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

    pub fn show(self) -> Result<EntryResult, Error> {
        let colors = self.colors.unwrap_or_else(|| crate::ui::detect_theme());

        // First pass: calculate LOGICAL dimensions using scale 1.0
        let temp_font = Font::load(1.0);
        let temp_prompt_height = if !self.text.is_empty() {
            temp_font
                .render(&self.text)
                .with_max_width(BASE_INPUT_WIDTH as f32)
                .finish()
                .height()
        } else {
            0
        };
        let temp_input = TextInput::new(BASE_INPUT_WIDTH);

        let logical_buttons_width = ok_cancel_logical_width(
            &temp_font,
            self.ok_label.as_deref().unwrap_or("OK"),
            self.cancel_label.as_deref().unwrap_or("Cancel"),
        );
        let logical_content_width = BASE_INPUT_WIDTH.max(logical_buttons_width);
        let calc_width = logical_content_width + BASE_PADDING * 2;
        let calc_height = BASE_PADDING * 3
            + temp_prompt_height
            + (if temp_prompt_height > 0 {
                BASE_BUTTON_SPACING
            } else {
                0
            })
            + temp_input.height()
            + BASE_BUTTON_SPACING
            + BASE_BUTTON_HEIGHT;

        drop(temp_font);
        drop(temp_input);

        // Use custom dimensions if provided, otherwise use calculated defaults
        let logical_width = self.width.unwrap_or(calc_width) as u16;
        let logical_height = self.height.unwrap_or(calc_height) as u16;

        // Create window with LOGICAL dimensions
        let (mut window, scale, physical_width, physical_height) = open_window(
            &self.title,
            "Entry",
            logical_width as u32,
            logical_height as u32,
        )?;

        // Now create everything at PHYSICAL scale
        let font = Font::load(scale);

        // Scale dimensions for physical rendering
        let padding = (BASE_PADDING as f32 * scale) as u32;

        // Input should fill available width
        let input_width = physical_width - (padding * 2);

        // Create buttons at physical scale
        let mut ok_button = Button::new(self.ok_label.as_deref().unwrap_or("OK"), &font, scale);
        let mut cancel_button = Button::new(
            self.cancel_label.as_deref().unwrap_or("Cancel"),
            &font,
            scale,
        );

        // Create text input at physical scale
        let mut input = TextInput::new(input_width)
            .with_scale(scale)
            .with_password(self.hide_text)
            .with_default_text(&self.entry_text);
        input.set_focus(true);

        // Render prompt text at physical scale (wrapped to fit)
        let prompt_canvas = if !self.text.is_empty() {
            Some(
                font.render(&self.text)
                    .with_color(colors.text)
                    .with_max_width((physical_width - padding * 2) as f32)
                    .finish(),
            )
        } else {
            None
        };
        let prompt_height = prompt_canvas.as_ref().map(|c| c.height()).unwrap_or(0);

        // Position elements in physical coordinates
        let mut y = padding as i32;
        let prompt_y = y;
        if prompt_height > 0 {
            y += prompt_height as i32 + (BASE_BUTTON_SPACING as f32 * scale) as i32;
        }

        // Input position
        input.set_position(padding as i32, y);
        y += input.height() as i32 + (BASE_BUTTON_SPACING as f32 * scale) as i32;

        // Button positions (right-aligned)
        place_ok_cancel(
            &mut ok_button,
            &mut cancel_button,
            physical_width,
            padding,
            y,
            scale,
        );

        // Create canvas at PHYSICAL dimensions
        let mut canvas = Canvas::new(physical_width, physical_height);

        // Draw function
        let draw = |canvas: &mut Canvas,
                    colors: &Colors,
                    font: &Font,
                    prompt_canvas: &Option<Canvas>,
                    input: &TextInput,
                    ok_button: &Button,
                    cancel_button: &Button,
                    padding: u32,
                    prompt_y: i32,
                    scale: f32| {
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

            // Draw input
            input.draw_to(canvas, colors, font);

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
            &input,
            &ok_button,
            &cancel_button,
            padding,
            prompt_y,
            scale,
        );
        window.set_contents(&canvas)?;
        window.show()?;

        // Event loop
        let mut window_dragging = false;
        let mut cursor_x = 0i32;
        let mut cursor_y = 0i32;
        let deadline = self
            .timeout
            .map(|secs| Instant::now() + Duration::from_secs(secs as u64));

        let mut queued = None;
        let mut redraw_pending = false;
        loop {
            if let Some(deadline) = deadline
                && Instant::now() >= deadline
            {
                return Ok(EntryResult::Timeout);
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

            match &event {
                WindowEvent::CloseRequested => {
                    return Ok(EntryResult::Closed);
                }
                WindowEvent::RedrawRequested => {
                    draw(
                        &mut canvas,
                        colors,
                        &font,
                        &prompt_canvas,
                        &input,
                        &ok_button,
                        &cancel_button,
                        padding,
                        prompt_y,
                        scale,
                    );
                    window.set_contents(&canvas)?;
                }
                WindowEvent::CursorMove(pos) => {
                    if window_dragging {
                        let _ = window.start_drag();
                        window_dragging = false;
                    }

                    cursor_x = pos.x as i32;
                    cursor_y = pos.y as i32;

                    // Check if cursor is over the input field
                    let ix = input.x();
                    let iy = input.y();
                    let iw = input.width();
                    let ih = input.height();

                    let over_input = cursor_x >= ix
                        && cursor_x < ix + iw as i32
                        && cursor_y >= iy
                        && cursor_y < iy + ih as i32;

                    let _ = window.set_cursor(if over_input {
                        CursorShape::Text
                    } else {
                        CursorShape::Default
                    });
                }
                WindowEvent::KeyPress(key_event) => {
                    if key_event.keysym == KEY_ESCAPE {
                        return Ok(EntryResult::Closed);
                    }
                }
                WindowEvent::ButtonPress(crate::backend::MouseButton::Left, _) => {
                    // Dragging the background moves the window; dragging inside the
                    // field selects text, so the two must not both claim the press
                    window_dragging = !point_in_rect(
                        cursor_x,
                        cursor_y,
                        input.x(),
                        input.y(),
                        input.width(),
                        input.height(),
                    ) && !point_in_widget(cursor_x, cursor_y, &ok_button)
                        && !point_in_widget(cursor_x, cursor_y, &cancel_button);
                }
                WindowEvent::ButtonRelease(crate::backend::MouseButton::Left, _) => {
                    window_dragging = false;
                }
                _ => {}
            }

            // Process input events
            let mut needs_redraw = input.process_event(&event);

            // Check for Enter key submission
            if input.was_submitted() {
                return Ok(EntryResult::Text(input.text().to_string()));
            }

            // Process button events
            if ok_button.process_event(&event) {
                needs_redraw = true;
            }
            if cancel_button.process_event(&event) {
                needs_redraw = true;
            }

            if ok_button.was_clicked() {
                return Ok(EntryResult::Text(input.text().to_string()));
            }
            if cancel_button.was_clicked() {
                return Ok(EntryResult::Cancelled);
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
                    &input,
                    &ok_button,
                    &cancel_button,
                    padding,
                    prompt_y,
                    scale,
                );
                window.set_contents(&canvas)?;
            }
        }
    }
}

impl Default for EntryBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        backend::{
            WindowEvent,
            scripted::{first_frame, key, script},
        },
        ui::{KEY_ESCAPE, KEY_RETURN},
    };

    #[test]
    fn labels_replace_ok_and_cancel() {
        let plain = first_frame(|| EntryBuilder::new().show());
        let ok = first_frame(|| EntryBuilder::new().ok_label("Go").show());
        let cancel = first_frame(|| EntryBuilder::new().cancel_label("Stop").show());
        let empty = first_frame(|| EntryBuilder::new().ok_label("").show());
        assert_ne!(plain, ok);
        assert_ne!(plain, cancel);
        assert_eq!(plain, empty);
    }

    #[test]
    fn queued_escape_is_not_dropped() {
        script(vec![
            vec![WindowEvent::TextInput('a'), key(KEY_ESCAPE)],
            vec![WindowEvent::TextInput('b'), key(KEY_RETURN)],
        ]);
        let result = EntryBuilder::new().show().unwrap();
        assert!(matches!(result, EntryResult::Closed));
    }
}
