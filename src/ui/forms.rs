//! Forms dialog implementation for multiple input fields.

use std::time::{Duration, Instant};

use crate::{
    backend::{CursorShape, Window, WindowEvent},
    error::Error,
    render::{Canvas, Font},
    ui::{
        BASE_BUTTON_HEIGHT, BASE_CORNER_RADIUS, Colors, KEY_ESCAPE, KEY_ISO_LEFT_TAB, KEY_RETURN,
        KEY_TAB, button_row_y, ok_cancel_logical_width, open_window, place_ok_cancel,
        widgets::{Widget, button::Button, point_in_widget, text_input::TextInput},
    },
};

const BASE_PADDING: u32 = 20;
const BASE_FIELD_HEIGHT: u32 = 32;
const BASE_FIELD_SPACING: u32 = 12;
const BASE_LABEL_WIDTH: u32 = 120;
const BASE_INPUT_WIDTH: u32 = 250;
const BASE_MIN_WIDTH: u32 = 420;
const BASE_PROMPT_SPACING: u32 = 16;
const BASE_LABEL_GAP: u32 = 10;

/// Field type for forms.
#[derive(Debug, Clone)]
pub enum FormField {
    /// Text entry field.
    Entry(String),
    /// Password field (hidden text).
    Password(String),
}

impl FormField {
    pub fn label(&self) -> &str {
        match self {
            FormField::Entry(label) => label,
            FormField::Password(label) => label,
        }
    }

    pub fn is_password(&self) -> bool {
        matches!(self, FormField::Password(_))
    }
}

/// Forms dialog result.
#[derive(Debug, Clone)]
pub enum FormsResult {
    /// User entered values and clicked OK.
    Values(Vec<String>),
    /// User cancelled the dialog.
    Cancelled,
    /// Dialog was closed.
    Closed,
    /// The --timeout elapsed before the user answered.
    Timeout,
}

impl FormsResult {
    pub fn exit_code(&self) -> i32 {
        match self {
            FormsResult::Timeout => 5,
            FormsResult::Values(_) => 0,
            FormsResult::Cancelled => 1,
            FormsResult::Closed => 1,
        }
    }
}

/// Forms dialog builder.
pub struct FormsBuilder {
    title: String,
    text: String,
    fields: Vec<FormField>,
    separator: String,
    width: Option<u32>,
    height: Option<u32>,
    colors: Option<&'static Colors>,
    ok_label: Option<String>,
    cancel_label: Option<String>,
    timeout: Option<u32>,
}

impl FormsBuilder {
    pub fn new() -> Self {
        Self {
            title: String::new(),
            text: String::new(),
            fields: Vec::new(),
            separator: "|".to_string(),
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

    /// Add a text entry field.
    pub fn add_entry(mut self, label: &str) -> Self {
        self.fields.push(FormField::Entry(label.to_string()));
        self
    }

    /// Add a password field.
    pub fn add_password(mut self, label: &str) -> Self {
        self.fields.push(FormField::Password(label.to_string()));
        self
    }

    /// Set the output separator (default: "|").
    pub fn separator(mut self, sep: &str) -> Self {
        self.separator = sep.to_string();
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

    pub fn show(self) -> Result<FormsResult, Error> {
        if self.fields.is_empty() {
            return Ok(FormsResult::Values(Vec::new()));
        }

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

        let logical_buttons_width = ok_cancel_logical_width(
            &temp_font,
            self.ok_label.as_deref().unwrap_or("OK"),
            self.cancel_label.as_deref().unwrap_or("Cancel"),
        );
        let logical_content_width =
            (BASE_LABEL_WIDTH + BASE_INPUT_WIDTH + BASE_LABEL_GAP).max(logical_buttons_width);
        let calc_width = (logical_content_width + BASE_PADDING * 2).max(BASE_MIN_WIDTH);

        // Height: padding + text + fields + buttons + padding
        let fields_height = self.fields.len() as u32 * (BASE_FIELD_HEIGHT + BASE_FIELD_SPACING);
        let calc_height = BASE_PADDING * 2
            + temp_prompt_height
            + (if temp_prompt_height > 0 {
                BASE_PROMPT_SPACING
            } else {
                0
            })
            + fields_height
            + BASE_PROMPT_SPACING
            + BASE_BUTTON_HEIGHT;

        drop(temp_font);

        // Use custom dimensions if provided, otherwise use calculated defaults
        let logical_width = self.width.unwrap_or(calc_width) as u16;
        let logical_height = self.height.unwrap_or(calc_height) as u16;

        // Create window with LOGICAL dimensions
        let (mut window, scale, physical_width, physical_height) = open_window(
            &self.title,
            "Forms",
            logical_width as u32,
            logical_height as u32,
        )?;

        // Now create everything at PHYSICAL scale
        let font = Font::load(scale);

        // Scale dimensions for physical rendering
        let padding = (BASE_PADDING as f32 * scale) as u32;
        let field_height = (BASE_FIELD_HEIGHT as f32 * scale) as u32;
        let field_spacing = (BASE_FIELD_SPACING as f32 * scale) as u32;
        let label_width = (BASE_LABEL_WIDTH as f32 * scale) as u32;
        let input_width = (BASE_INPUT_WIDTH as f32 * scale) as u32;

        // Create buttons at physical scale
        let mut ok_button = Button::new(self.ok_label.as_deref().unwrap_or("OK"), &font, scale);
        let mut cancel_button = Button::new(
            self.cancel_label.as_deref().unwrap_or("Cancel"),
            &font,
            scale,
        );

        // Render prompt text at physical scale (wrapped to fit)
        let prompt_canvas = if !self.text.is_empty() {
            Some(
                font.render(&self.text)
                    .with_color(colors.text)
                    .with_max_width(input_width as f32)
                    .finish(),
            )
        } else {
            None
        };
        let prompt_height = prompt_canvas.as_ref().map(|c| c.height()).unwrap_or(0);

        // Create text inputs for each field
        let mut inputs: Vec<TextInput> = self
            .fields
            .iter()
            .map(|field| {
                TextInput::new(input_width)
                    .with_scale(scale)
                    .with_password(field.is_password())
            })
            .collect();

        // Set first input as focused
        if !inputs.is_empty() {
            inputs[0].set_focus(true);
        }
        let mut focused_index = 0usize;

        // Layout calculation
        let mut y = padding as i32;
        let prompt_y = y;
        if prompt_height > 0 {
            y += prompt_height as i32 + (BASE_PROMPT_SPACING as f32 * scale) as i32;
        }

        // Position inputs
        let label_x = padding as i32;
        let input_x = padding as i32 + label_width as i32 + (BASE_LABEL_GAP as f32 * scale) as i32;
        let mut field_positions: Vec<i32> = Vec::new();

        for (i, input) in inputs.iter_mut().enumerate() {
            let field_y = y + (i as u32 * (field_height + field_spacing)) as i32;
            field_positions.push(field_y);
            input.set_position(input_x, field_y);
        }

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

        // Track cursor position
        let mut cursor_x = 0i32;
        let mut cursor_y = 0i32;

        // Create canvas at PHYSICAL dimensions
        let mut canvas = Canvas::new(physical_width, physical_height);

        // Draw function
        let draw = |canvas: &mut Canvas,
                    colors: &Colors,
                    font: &Font,
                    prompt_canvas: &Option<Canvas>,
                    fields: &[FormField],
                    inputs: &[TextInput],
                    ok_button: &Button,
                    cancel_button: &Button,
                    // Layout params
                    padding: u32,
                    label_x: i32,
                    field_positions: &[i32],
                    field_height: u32,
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

            // Draw fields
            for (i, (field, input)) in fields.iter().zip(inputs.iter()).enumerate() {
                let field_y = field_positions[i];

                // Draw label (vertically centered with input, wrapped if needed)
                let label_canvas = font
                    .render(field.label())
                    .with_color(colors.text)
                    .with_max_width(label_width as f32)
                    .finish();
                let label_y = field_y + (field_height as i32 - label_canvas.height() as i32) / 2;
                canvas.draw_canvas(&label_canvas, label_x, label_y);

                // Draw input
                input.draw_to(canvas, colors, font);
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
            &self.fields,
            &inputs,
            &ok_button,
            &cancel_button,
            padding,
            label_x,
            &field_positions,
            field_height,
            prompt_y,
            scale,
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
                return Ok(FormsResult::Timeout);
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
                WindowEvent::CloseRequested => return Ok(FormsResult::Closed),
                WindowEvent::RedrawRequested => needs_redraw = true,
                WindowEvent::CursorMove(pos) => {
                    if window_dragging {
                        let _ = window.start_drag();
                        window_dragging = false;
                    }

                    cursor_x = pos.x as i32;
                    cursor_y = pos.y as i32;

                    // Check if cursor is over any input field and update cursor shape
                    let mut over_input = false;
                    for input in inputs.iter() {
                        let ix = input.x();
                        let iy = input.y();
                        let iw = input.width();
                        let ih = input.height();

                        if cursor_x >= ix
                            && cursor_x < ix + iw as i32
                            && cursor_y >= iy
                            && cursor_y < iy + ih as i32
                        {
                            over_input = true;
                            break;
                        }
                    }
                    let _ = window.set_cursor(if over_input {
                        CursorShape::Text
                    } else {
                        CursorShape::Default
                    });
                }
                WindowEvent::ButtonPress(crate::backend::MouseButton::Left, _) => {
                    // Dragging the background moves the window; dragging inside a
                    // field selects text, so the two must not both claim the press
                    window_dragging = !point_in_widget(cursor_x, cursor_y, &ok_button)
                        && !point_in_widget(cursor_x, cursor_y, &cancel_button);
                    for (i, input) in inputs.iter().enumerate() {
                        let ix = input.x();
                        let iy = input.y();
                        let iw = input.width();
                        let ih = input.height();

                        if cursor_x >= ix
                            && cursor_x < ix + iw as i32
                            && cursor_y >= iy
                            && cursor_y < iy + ih as i32
                        {
                            window_dragging = false;
                            if i != focused_index {
                                inputs[focused_index].set_focus(false);
                                focused_index = i;
                                inputs[focused_index].set_focus(true);
                                needs_redraw = true;
                            }
                            break;
                        }
                    }
                }
                WindowEvent::ButtonRelease(crate::backend::MouseButton::Left, _) => {
                    window_dragging = false;
                }
                WindowEvent::KeyPress(key_event) => {
                    match key_event.keysym {
                        KEY_TAB => {
                            // Move to next field
                            inputs[focused_index].set_focus(false);
                            focused_index = (focused_index + 1) % inputs.len();
                            inputs[focused_index].set_focus(true);
                            needs_redraw = true;
                        }
                        KEY_ISO_LEFT_TAB => {
                            // Move to previous field (Shift+Tab)
                            inputs[focused_index].set_focus(false);
                            focused_index = if focused_index == 0 {
                                inputs.len() - 1
                            } else {
                                focused_index - 1
                            };
                            inputs[focused_index].set_focus(true);
                            needs_redraw = true;
                        }
                        KEY_RETURN => {
                            // Submit form
                            let values: Vec<String> = inputs
                                .iter()
                                .map(|input| input.text().to_string())
                                .collect();
                            return Ok(FormsResult::Values(values));
                        }
                        KEY_ESCAPE => {
                            return Ok(FormsResult::Cancelled);
                        }
                        _ => {}
                    }
                }
                _ => {}
            }

            // Process input events for focused field
            if inputs[focused_index].process_event(&event) {
                needs_redraw = true;
            }

            // Check for submission via input
            if inputs[focused_index].was_submitted() {
                let values: Vec<String> = inputs
                    .iter()
                    .map(|input| input.text().to_string())
                    .collect();
                return Ok(FormsResult::Values(values));
            }

            // Process button events
            needs_redraw |= ok_button.process_event(&event);
            needs_redraw |= cancel_button.process_event(&event);

            if ok_button.was_clicked() {
                let values: Vec<String> = inputs
                    .iter()
                    .map(|input| input.text().to_string())
                    .collect();
                return Ok(FormsResult::Values(values));
            }
            if cancel_button.was_clicked() {
                return Ok(FormsResult::Cancelled);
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
                    &self.fields,
                    &inputs,
                    &ok_button,
                    &cancel_button,
                    padding,
                    label_x,
                    &field_positions,
                    field_height,
                    prompt_y,
                    scale,
                );
                window.set_contents(&canvas)?;
            }
        }
    }
}

impl Default for FormsBuilder {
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
        ui::{KEY_RETURN, KEY_TAB},
    };

    #[test]
    fn labels_replace_ok_and_cancel() {
        let plain = first_frame(|| FormsBuilder::new().add_entry("Name").show());
        let ok = first_frame(|| FormsBuilder::new().add_entry("Name").ok_label("Go").show());
        let cancel = first_frame(|| {
            FormsBuilder::new()
                .add_entry("Name")
                .cancel_label("Stop")
                .show()
        });
        let empty = first_frame(|| FormsBuilder::new().add_entry("Name").ok_label("").show());
        assert_ne!(plain, ok);
        assert_ne!(plain, cancel);
        assert_eq!(plain, empty);
    }

    #[test]
    fn queued_tab_moves_typing_to_the_next_field() {
        script(vec![vec![
            WindowEvent::TextInput('a'),
            key(KEY_TAB),
            WindowEvent::TextInput('b'),
            key(KEY_RETURN),
        ]]);
        let result = FormsBuilder::new()
            .add_entry("First")
            .add_entry("Second")
            .show()
            .unwrap();
        let FormsResult::Values(values) = result else {
            panic!("expected values, got {result:?}");
        };
        assert_eq!(values, ["a", "b"]);
    }
}
