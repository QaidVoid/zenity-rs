//! Calendar date picker dialog implementation.

use std::time::{Duration, Instant};

use crate::{
    backend::{MouseButton, Window, WindowEvent},
    error::Error,
    render::{Canvas, Font, rgb},
    ui::{
        BASE_CORNER_RADIUS, Colors, KEY_DOWN, KEY_ESCAPE, KEY_LEFT, KEY_RETURN, KEY_RIGHT, KEY_UP,
        button_row_y, darken, open_window, place_ok_cancel,
        widgets::{Widget, button::Button, point_in_rect, point_in_widget},
    },
};

const BASE_PADDING: u32 = 16;
const BASE_CELL_SIZE: u32 = 36;
const BASE_HEADER_HEIGHT: u32 = 40;
const BASE_DAY_HEADER_HEIGHT: u32 = 28;
const BASE_DROPDOWN_ITEM_HEIGHT: u32 = 24;
const BASE_TEXT_HEIGHT: u32 = 24;
const BASE_FOOTER_HEIGHT: u32 = 50;
const BASE_TEXT_GAP: u32 = 8;

/// Calendar dialog result.
#[derive(Debug, Clone)]
pub enum CalendarResult {
    /// User selected a date.
    Selected { year: u32, month: u32, day: u32 },
    /// User cancelled.
    Cancelled,
    /// Dialog was closed.
    Closed,
    /// The --timeout elapsed before the user answered.
    Timeout,
}

impl CalendarResult {
    pub fn exit_code(&self) -> i32 {
        match self {
            CalendarResult::Timeout => 5,
            CalendarResult::Selected {
                ..
            } => 0,
            CalendarResult::Cancelled => 1,
            CalendarResult::Closed => 1,
        }
    }

    /// Returns the date as a string in YYYY-MM-DD format.
    pub fn to_string(&self) -> Option<String> {
        match self {
            CalendarResult::Selected {
                year,
                month,
                day,
            } => Some(format!("{:04}-{:02}-{:02}", year, month, day)),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum DropdownState {
    None,
    Month,
    Year,
}

/// Calendar dialog builder.
pub struct CalendarBuilder {
    title: String,
    text: String,
    year: Option<u32>,
    month: Option<u32>,
    day: Option<u32>,
    width: Option<u32>,
    height: Option<u32>,
    colors: Option<&'static Colors>,
    ok_label: Option<String>,
    cancel_label: Option<String>,
    timeout: Option<u32>,
}

impl CalendarBuilder {
    pub fn new() -> Self {
        Self {
            title: String::new(),
            text: String::new(),
            year: None,
            month: None,
            day: None,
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

    /// Set initial year (at least 1).
    pub fn year(mut self, year: u32) -> Self {
        self.year = Some(year.max(1));
        self
    }

    /// Set initial month (1-12).
    pub fn month(mut self, month: u32) -> Self {
        self.month = Some(month.clamp(1, 12));
        self
    }

    /// Set initial day (1-31).
    pub fn day(mut self, day: u32) -> Self {
        self.day = Some(day.clamp(1, 31));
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

    pub fn show(self) -> Result<CalendarResult, Error> {
        let colors = self.colors.unwrap_or_else(|| crate::ui::detect_theme());

        // Calculate logical dimensions at scale 1.0
        let logical_grid_width = BASE_CELL_SIZE * 7;
        let logical_text_height = if self.text.is_empty() {
            0
        } else {
            BASE_TEXT_HEIGHT
        };
        let calc_width = logical_grid_width + BASE_PADDING * 2;
        let calc_height = BASE_PADDING * 2
            + logical_text_height
            + BASE_HEADER_HEIGHT
            + BASE_DAY_HEADER_HEIGHT
            + BASE_CELL_SIZE * 6
            + BASE_FOOTER_HEIGHT;

        // Use custom dimensions if provided, otherwise use calculated defaults
        let logical_width = self.width.unwrap_or(calc_width);
        let logical_height = self.height.unwrap_or(calc_height);

        // Create window with LOGICAL dimensions
        // Calendar lays out from logical units, so the physical size is unused here.
        let (mut window, scale, _, _) = open_window(
            &self.title,
            "Calendar selection",
            logical_width,
            logical_height,
        )?;

        // Now create everything at PHYSICAL scale
        let font = Font::load(scale);

        // Scale dimensions for physical rendering
        let padding = (BASE_PADDING as f32 * scale) as u32;
        let cell_size = (BASE_CELL_SIZE as f32 * scale) as u32;
        let header_height = (BASE_HEADER_HEIGHT as f32 * scale) as u32;
        let day_header_height = (BASE_DAY_HEADER_HEIGHT as f32 * scale) as u32;

        // Calculate physical dimensions
        let grid_width = cell_size * 7;
        let text_height = if self.text.is_empty() {
            0
        } else {
            (BASE_TEXT_HEIGHT as f32 * scale) as u32
        };
        let width = grid_width + padding * 2;
        let height = padding * 2
            + text_height
            + header_height
            + day_header_height
            + cell_size * 6
            + (BASE_FOOTER_HEIGHT as f32 * scale) as u32;

        // Get current date as default
        let now = current_date();
        let mut year = self.year.unwrap_or(now.0);
        let mut month = self.month.unwrap_or(now.1);
        let mut selected_day = clamp_day(year, month, self.day.unwrap_or(now.2));

        // Create buttons at physical scale
        let mut ok_button = Button::new(self.ok_label.as_deref().unwrap_or("OK"), &font, scale);
        let mut cancel_button = Button::new(
            self.cancel_label.as_deref().unwrap_or("Cancel"),
            &font,
            scale,
        );

        // Layout in physical coordinates
        let mut y = padding as i32;
        let text_y = y;
        if !self.text.is_empty() {
            y += text_height as i32 + (BASE_TEXT_GAP as f32 * scale) as i32;
        }

        let calendar_x = padding as i32;
        let calendar_y = y;

        let button_y = button_row_y(height, padding, scale);
        place_ok_cancel(
            &mut ok_button,
            &mut cancel_button,
            width,
            padding,
            button_y,
            scale,
        );

        // Create canvas at PHYSICAL dimensions
        let mut canvas = Canvas::new(width, height);
        let mut mouse_x = 0i32;
        let mut mouse_y = 0i32;
        let mut hovered_day: Option<u32> = None;
        let mut dropdown = DropdownState::None;
        let mut dropdown_hover: Option<usize> = None;
        let mut year_scroll_offset: i32 = 0;

        // Initial draw
        draw_calendar(
            &mut canvas,
            colors,
            &font,
            &self.text,
            text_y,
            calendar_x,
            calendar_y,
            grid_width,
            year,
            month,
            selected_day,
            hovered_day,
            dropdown,
            dropdown_hover,
            year_scroll_offset,
            &ok_button,
            &cancel_button,
            scale,
        );
        window.set_contents(&canvas)?;
        window.show()?;

        let grid_y = calendar_y + header_height as i32 + day_header_height as i32;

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
                return Ok(CalendarResult::Timeout);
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
                WindowEvent::CloseRequested => return Ok(CalendarResult::Closed),
                WindowEvent::RedrawRequested => needs_redraw = true,
                WindowEvent::CursorMove(pos) => {
                    if window_dragging {
                        let _ = window.start_drag();
                        window_dragging = false;
                    }

                    mouse_x = pos.x as i32;
                    mouse_y = pos.y as i32;

                    // Handle dropdown hover
                    if dropdown != DropdownState::None {
                        let old_hover = dropdown_hover;
                        dropdown_hover = get_dropdown_hover(
                            dropdown, mouse_x, mouse_y, calendar_x, calendar_y, scale,
                        );
                        if old_hover != dropdown_hover {
                            needs_redraw = true;
                        }
                    } else {
                        // Handle day hover
                        let old_hovered = hovered_day;
                        hovered_day = day_at(
                            year,
                            month,
                            (mouse_x, mouse_y),
                            (calendar_x, grid_y),
                            cell_size,
                        );

                        if old_hovered != hovered_day {
                            needs_redraw = true;
                        }
                    }
                }
                WindowEvent::ButtonPress(MouseButton::Left, _) => {
                    // Dragging the background moves the window; dragging the grid or a
                    // button belongs to the dialog
                    let calendar_w = width.saturating_sub(padding * 2);
                    let calendar_h = (button_y - calendar_y).max(0) as u32;
                    window_dragging = !point_in_rect(
                        mouse_x, mouse_y, calendar_x, calendar_y, calendar_w, calendar_h,
                    ) && !point_in_widget(mouse_x, mouse_y, &ok_button)
                        && !point_in_widget(mouse_x, mouse_y, &cancel_button);

                    let header_y = calendar_y;

                    // Handle dropdown selection
                    if dropdown != DropdownState::None {
                        if let Some(idx) = dropdown_hover {
                            match dropdown {
                                DropdownState::Month => {
                                    month = idx as u32 + 1;
                                    selected_day = selected_day.min(days_in_month(year, month));
                                }
                                DropdownState::Year => {
                                    let base_year = year as i32 - 5 + year_scroll_offset;
                                    year = (base_year + idx as i32).max(1) as u32;
                                    selected_day = selected_day.min(days_in_month(year, month));
                                }
                                DropdownState::None => {}
                            }
                        }
                        dropdown = DropdownState::None;
                        dropdown_hover = None;
                        needs_redraw = true;
                    }
                    // Check header clicks
                    else if mouse_y >= header_y && mouse_y < header_y + header_height as i32 {
                        let month_text_width = font.render(month_name(month)).finish().width();
                        let year_text_width = font.render(&year.to_string()).finish().width();
                        let today_text_width = font.render("Today").finish().width();
                        let layout = header_layout(
                            calendar_x,
                            grid_width,
                            scale,
                            month_text_width,
                            year_text_width,
                            today_text_width,
                        );

                        // Check in order from left to right
                        if mouse_x < layout.prev_arrow_end {
                            // Previous month
                            (year, month) = prev_month(year, month);
                            selected_day = selected_day.min(days_in_month(year, month));
                            needs_redraw = true;
                        } else if mouse_x >= layout.month_x && mouse_x < layout.month_end {
                            // Month click
                            dropdown = DropdownState::Month;
                            dropdown_hover = Some((month - 1) as usize);
                            needs_redraw = true;
                        } else if mouse_x >= layout.year_x && mouse_x < layout.year_end {
                            // Year click
                            dropdown = DropdownState::Year;
                            dropdown_hover = Some(5); // Current year is at index 5
                            year_scroll_offset = 0;
                            needs_redraw = true;
                        } else if mouse_x >= layout.today_x && mouse_x < layout.next_arrow_start {
                            // Today click
                            let today = current_date();
                            year = today.0;
                            month = today.1;
                            selected_day = today.2;
                            needs_redraw = true;
                        } else if mouse_x >= layout.next_arrow_start {
                            // Next month
                            if month == 12 {
                                month = 1;
                                year += 1;
                            } else {
                                month += 1;
                            }
                            selected_day = selected_day.min(days_in_month(year, month));
                            needs_redraw = true;
                        }
                    }
                    // Check day click
                    else if let Some(day) = day_at(
                        year,
                        month,
                        (mouse_x, mouse_y),
                        (calendar_x, grid_y),
                        cell_size,
                    ) {
                        selected_day = day;
                        needs_redraw = true;
                    }
                }
                WindowEvent::ButtonRelease(MouseButton::Left, _) => {
                    window_dragging = false;
                }
                WindowEvent::Scroll(dir) => {
                    if dropdown == DropdownState::Year {
                        match dir {
                            crate::backend::ScrollDirection::Up => {
                                year_scroll_offset -= 1;
                                needs_redraw = true;
                            }
                            crate::backend::ScrollDirection::Down => {
                                year_scroll_offset += 1;
                                needs_redraw = true;
                            }
                            _ => {}
                        }
                    }
                }
                WindowEvent::KeyPress(key_event) => {
                    // Handle dropdown keyboard navigation
                    if dropdown != DropdownState::None {
                        let max_items = match dropdown {
                            DropdownState::Month => 12,
                            DropdownState::Year => 11,
                            DropdownState::None => 0,
                        };

                        match key_event.keysym {
                            KEY_ESCAPE => {
                                dropdown = DropdownState::None;
                                dropdown_hover = None;
                                needs_redraw = true;
                            }
                            KEY_UP => {
                                let current = dropdown_hover.unwrap_or(0);
                                if current > 0 {
                                    dropdown_hover = Some(current - 1);
                                } else if dropdown == DropdownState::Year {
                                    // Scroll up for year dropdown
                                    year_scroll_offset -= 1;
                                }
                                needs_redraw = true;
                            }
                            KEY_DOWN => {
                                let current = dropdown_hover.unwrap_or(0);
                                if current + 1 < max_items {
                                    dropdown_hover = Some(current + 1);
                                } else if dropdown == DropdownState::Year {
                                    // Scroll down for year dropdown
                                    year_scroll_offset += 1;
                                }
                                needs_redraw = true;
                            }
                            KEY_RETURN => {
                                if let Some(idx) = dropdown_hover {
                                    match dropdown {
                                        DropdownState::Month => {
                                            month = idx as u32 + 1;
                                            selected_day =
                                                selected_day.min(days_in_month(year, month));
                                        }
                                        DropdownState::Year => {
                                            let base_year = year as i32 - 5 + year_scroll_offset;
                                            year = (base_year + idx as i32).max(1) as u32;
                                            selected_day =
                                                selected_day.min(days_in_month(year, month));
                                        }
                                        DropdownState::None => {}
                                    }
                                }
                                dropdown = DropdownState::None;
                                dropdown_hover = None;
                                needs_redraw = true;
                            }
                            _ => {}
                        }
                    } else {
                        match key_event.keysym {
                            KEY_LEFT => {
                                if selected_day > 1 {
                                    selected_day -= 1;
                                } else {
                                    (year, month) = prev_month(year, month);
                                    selected_day = days_in_month(year, month);
                                }
                                needs_redraw = true;
                            }
                            KEY_RIGHT => {
                                if selected_day < days_in_month(year, month) {
                                    selected_day += 1;
                                } else {
                                    if month == 12 {
                                        month = 1;
                                        year += 1;
                                    } else {
                                        month += 1;
                                    }
                                    selected_day = 1;
                                }
                                needs_redraw = true;
                            }
                            KEY_UP => {
                                if selected_day > 7 {
                                    selected_day -= 7;
                                } else {
                                    (year, month) = prev_month(year, month);
                                    let days_prev = days_in_month(year, month);
                                    selected_day = days_prev - (7 - selected_day);
                                }
                                needs_redraw = true;
                            }
                            KEY_DOWN => {
                                let days_in = days_in_month(year, month);
                                if selected_day + 7 <= days_in {
                                    selected_day += 7;
                                } else {
                                    let overflow = selected_day + 7 - days_in;
                                    if month == 12 {
                                        month = 1;
                                        year += 1;
                                    } else {
                                        month += 1;
                                    }
                                    selected_day = overflow;
                                }
                                needs_redraw = true;
                            }
                            KEY_RETURN => {
                                return Ok(CalendarResult::Selected {
                                    year,
                                    month,
                                    day: selected_day,
                                });
                            }
                            KEY_ESCAPE => {
                                return Ok(CalendarResult::Cancelled);
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            }

            if dropdown == DropdownState::None && hovered_day.is_some() {
                let fresh = day_at(
                    year,
                    month,
                    (mouse_x, mouse_y),
                    (calendar_x, grid_y),
                    cell_size,
                );
                if fresh != hovered_day {
                    hovered_day = fresh;
                    needs_redraw = true;
                }
            }

            needs_redraw |= ok_button.process_event(&event);
            needs_redraw |= cancel_button.process_event(&event);

            if ok_button.was_clicked() {
                return Ok(CalendarResult::Selected {
                    year,
                    month,
                    day: selected_day,
                });
            }
            if cancel_button.was_clicked() {
                return Ok(CalendarResult::Cancelled);
            }

            queued = window.poll_for_event()?;
            redraw_pending |= needs_redraw;
            if redraw_pending && queued.is_none() {
                redraw_pending = false;
                draw_calendar(
                    &mut canvas,
                    colors,
                    &font,
                    &self.text,
                    text_y,
                    calendar_x,
                    calendar_y,
                    grid_width,
                    year,
                    month,
                    selected_day,
                    hovered_day,
                    dropdown,
                    dropdown_hover,
                    year_scroll_offset,
                    &ok_button,
                    &cancel_button,
                    scale,
                );
                window.set_contents(&canvas)?;
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_calendar(
    canvas: &mut Canvas,
    colors: &Colors,
    font: &Font,
    text: &str,
    text_y: i32,
    calendar_x: i32,
    calendar_y: i32,
    grid_width: u32,
    year: u32,
    month: u32,
    selected_day: u32,
    hovered_day: Option<u32>,
    dropdown: DropdownState,
    dropdown_hover: Option<usize>,
    year_scroll_offset: i32,
    ok_button: &Button,
    cancel_button: &Button,
    scale: f32,
) {
    // Scale dimensions
    let padding = (BASE_PADDING as f32 * scale) as u32;
    let cell_size = (BASE_CELL_SIZE as f32 * scale) as u32;
    let header_height = (BASE_HEADER_HEIGHT as f32 * scale) as u32;
    let day_header_height = (BASE_DAY_HEADER_HEIGHT as f32 * scale) as u32;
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

    // Draw text prompt
    if !text.is_empty() {
        let tc = font.render(text).with_color(colors.text).finish();
        canvas.draw_canvas(&tc, padding as i32, text_y);
    }

    // Calendar background
    let cal_h = header_height + day_header_height + cell_size * 6;
    canvas.fill_rounded_rect(
        calendar_x as f32,
        calendar_y as f32,
        grid_width as f32,
        cal_h as f32,
        8.0 * scale,
        colors.input_bg,
    );

    // Header with month/year and navigation
    let header_y = calendar_y;
    let header_bg = darken(colors.input_bg, 0.03);
    canvas.fill_rounded_rect(
        calendar_x as f32,
        header_y as f32,
        grid_width as f32,
        header_height as f32,
        8.0 * scale,
        header_bg,
    );
    // Cover bottom corners
    canvas.fill_rect(
        calendar_x as f32,
        (header_y + header_height as i32 - (8.0 * scale) as i32) as f32,
        grid_width as f32,
        8.0 * scale,
        header_bg,
    );

    let nav_color = colors.text;
    let prev_arrow = font.render("<").with_color(nav_color).finish();
    let next_arrow = font.render(">").with_color(nav_color).finish();
    let month_text = font
        .render(month_name(month))
        .with_color(colors.text)
        .finish();
    let year_text = font
        .render(&year.to_string())
        .with_color(colors.text)
        .finish();
    let today_text = font.render("Today").with_color(rgb(80, 160, 100)).finish();

    let layout = header_layout(
        calendar_x,
        grid_width,
        scale,
        month_text.width(),
        year_text.width(),
        today_text.width(),
    );
    let header_text_y = header_y + (12.0 * scale) as i32;
    canvas.draw_canvas(&prev_arrow, layout.prev_arrow_x, header_text_y);
    canvas.draw_canvas(&next_arrow, layout.next_arrow_x, header_text_y);
    canvas.draw_canvas(&month_text, layout.month_x, header_text_y);
    canvas.draw_canvas(&year_text, layout.year_x, header_text_y);
    canvas.draw_canvas(&today_text, layout.today_x, header_text_y);

    // Day headers
    let day_header_y = header_y + header_height as i32;
    let days = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];
    for (i, day) in days.iter().enumerate() {
        let dx = calendar_x + (i as u32 * cell_size) as i32;
        let dt = font.render(day).with_color(rgb(140, 140, 140)).finish();
        let dtx = dx + (cell_size as i32 - dt.width() as i32) / 2;
        canvas.draw_canvas(&dt, dtx, day_header_y + (6.0 * scale) as i32);
    }

    // Calendar grid
    let grid_y = day_header_y + day_header_height as i32;
    let first_day = first_day_of_month(year, month);
    let days_in_month = days_in_month(year, month);
    let today = current_date();

    for day in 1..=days_in_month {
        let cell_idx = (first_day + day - 1) as i32;
        let row = cell_idx / 7;
        let col = cell_idx % 7;

        let cx = calendar_x + col * cell_size as i32;
        let cy = grid_y + row * cell_size as i32;

        let is_selected = day == selected_day;
        let is_hovered = hovered_day == Some(day);
        let is_today = year == today.0 && month == today.1 && day == today.2;

        // Cell background
        if is_selected {
            canvas.fill_rounded_rect(
                (cx + (2.0 * scale) as i32) as f32,
                (cy + (2.0 * scale) as i32) as f32,
                (cell_size - (4.0 * scale) as u32) as f32,
                (cell_size - (4.0 * scale) as u32) as f32,
                4.0 * scale,
                colors.input_border_focused,
            );
        } else if is_hovered {
            canvas.fill_rounded_rect(
                (cx + (2.0 * scale) as i32) as f32,
                (cy + (2.0 * scale) as i32) as f32,
                (cell_size - (4.0 * scale) as u32) as f32,
                (cell_size - (4.0 * scale) as u32) as f32,
                4.0 * scale,
                darken(colors.input_bg, 0.08),
            );
        }

        // Today indicator (ring)
        if is_today && !is_selected {
            canvas.stroke_rounded_rect(
                (cx + (4.0 * scale) as i32) as f32,
                (cy + (4.0 * scale) as i32) as f32,
                (cell_size - (8.0 * scale) as u32) as f32,
                (cell_size - (8.0 * scale) as u32) as f32,
                4.0 * scale,
                colors.input_border_focused,
                2.0 * scale,
            );
        }

        // Day number
        let day_str = day.to_string();
        let text_color = if is_selected {
            rgb(255, 255, 255)
        } else if col == 0 {
            rgb(200, 100, 100) // Sunday in red-ish
        } else {
            colors.text
        };
        let dt = font.render(&day_str).with_color(text_color).finish();
        let dtx = cx + (cell_size as i32 - dt.width() as i32) / 2;
        let dty = cy + (cell_size as i32 - dt.height() as i32) / 2;
        canvas.draw_canvas(&dt, dtx, dty);
    }

    // Border
    canvas.stroke_rounded_rect(
        calendar_x as f32,
        calendar_y as f32,
        grid_width as f32,
        cal_h as f32,
        8.0 * scale,
        colors.input_border,
        1.0,
    );

    // Buttons (draw before dropdowns so dropdowns appear on top)
    ok_button.draw_to(canvas, colors, font);
    cancel_button.draw_to(canvas, colors, font);

    // Draw dropdowns on top of everything
    if dropdown == DropdownState::Month {
        draw_month_dropdown(
            canvas,
            colors,
            font,
            calendar_x,
            calendar_y,
            month,
            dropdown_hover,
            scale,
        );
    } else if dropdown == DropdownState::Year {
        draw_year_dropdown(
            canvas,
            colors,
            font,
            calendar_x,
            calendar_y,
            year,
            year_scroll_offset,
            dropdown_hover,
            scale,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_month_dropdown(
    canvas: &mut Canvas,
    colors: &Colors,
    font: &Font,
    calendar_x: i32,
    calendar_y: i32,
    current_month: u32,
    hover: Option<usize>,
    scale: f32,
) {
    let header_height = (BASE_HEADER_HEIGHT as f32 * scale) as u32;
    let dropdown_item_height = (BASE_DROPDOWN_ITEM_HEIGHT as f32 * scale) as u32;

    let dropdown_x = calendar_x + (30.0 * scale) as i32;
    let dropdown_y = calendar_y + header_height as i32;
    let dropdown_w = (100.0 * scale) as u32;
    let dropdown_h = 6 * dropdown_item_height; // Show 6 items at a time

    // Background with shadow effect
    canvas.fill_rounded_rect(
        (dropdown_x + (3.0 * scale) as i32) as f32,
        (dropdown_y + (3.0 * scale) as i32) as f32,
        dropdown_w as f32,
        (dropdown_h * 2) as f32,
        6.0 * scale,
        rgb(0, 0, 0),
    );
    canvas.fill_rounded_rect(
        dropdown_x as f32,
        dropdown_y as f32,
        dropdown_w as f32,
        (dropdown_h * 2) as f32,
        6.0 * scale,
        colors.window_bg,
    );

    // Items
    for i in 0..12usize {
        let item_y = dropdown_y + (i as u32 * dropdown_item_height) as i32;
        let is_current = i + 1 == current_month as usize;
        let is_hovered = hover == Some(i);

        // Hover background - subtle gray
        if is_hovered {
            canvas.fill_rounded_rect(
                (dropdown_x + (4.0 * scale) as i32) as f32,
                (item_y + (2.0 * scale) as i32) as f32,
                (dropdown_w - (8.0 * scale) as u32) as f32,
                (dropdown_item_height - (4.0 * scale) as u32) as f32,
                4.0 * scale,
                rgb(70, 130, 180), // Steel blue for hover
            );
        }

        // Current month gets a checkmark
        let name = month_name(i as u32 + 1);
        let display_name = if is_current {
            format!("{} *", name)
        } else {
            name.to_string()
        };

        let text_color = if is_hovered {
            rgb(255, 255, 255)
        } else if is_current {
            rgb(70, 180, 130) // Teal for current
        } else {
            colors.text
        };
        let tc = font.render(&display_name).with_color(text_color).finish();
        canvas.draw_canvas(
            &tc,
            dropdown_x + (10.0 * scale) as i32,
            item_y + (4.0 * scale) as i32,
        );
    }

    // Border
    canvas.stroke_rounded_rect(
        dropdown_x as f32,
        dropdown_y as f32,
        dropdown_w as f32,
        (dropdown_h * 2) as f32,
        6.0 * scale,
        colors.input_border,
        1.0,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_year_dropdown(
    canvas: &mut Canvas,
    colors: &Colors,
    font: &Font,
    calendar_x: i32,
    calendar_y: i32,
    current_year: u32,
    scroll_offset: i32,
    hover: Option<usize>,
    scale: f32,
) {
    let header_height = (BASE_HEADER_HEIGHT as f32 * scale) as u32;
    let dropdown_item_height = (BASE_DROPDOWN_ITEM_HEIGHT as f32 * scale) as u32;

    let dropdown_x = calendar_x + (100.0 * scale) as i32;
    let dropdown_y = calendar_y + header_height as i32;
    let dropdown_w = (70.0 * scale) as u32;
    let visible_years = 11usize;
    let dropdown_h = visible_years as u32 * dropdown_item_height;

    // Background with shadow
    canvas.fill_rounded_rect(
        (dropdown_x + (3.0 * scale) as i32) as f32,
        (dropdown_y + (3.0 * scale) as i32) as f32,
        dropdown_w as f32,
        dropdown_h as f32,
        6.0 * scale,
        rgb(0, 0, 0),
    );
    canvas.fill_rounded_rect(
        dropdown_x as f32,
        dropdown_y as f32,
        dropdown_w as f32,
        dropdown_h as f32,
        6.0 * scale,
        colors.window_bg,
    );

    // Years centered around current year
    let base_year = current_year as i32 - 5 + scroll_offset;

    for i in 0..visible_years {
        let yr = base_year + i as i32;
        if yr < 1 {
            continue;
        }

        let item_y = dropdown_y + (i as u32 * dropdown_item_height) as i32;
        let is_current = yr == current_year as i32;
        let is_hovered = hover == Some(i);

        // Hover background
        if is_hovered {
            canvas.fill_rounded_rect(
                (dropdown_x + (4.0 * scale) as i32) as f32,
                (item_y + (2.0 * scale) as i32) as f32,
                (dropdown_w - (8.0 * scale) as u32) as f32,
                (dropdown_item_height - (4.0 * scale) as u32) as f32,
                4.0 * scale,
                rgb(70, 130, 180), // Steel blue for hover
            );
        }

        let yr_str = if is_current {
            format!("* {} *", yr)
        } else {
            yr.to_string()
        };

        let text_color = if is_hovered {
            rgb(255, 255, 255)
        } else if is_current {
            rgb(70, 180, 130) // Teal for current
        } else {
            colors.text
        };
        let tc = font.render(&yr_str).with_color(text_color).finish();
        let tx = dropdown_x + (dropdown_w as i32 - tc.width() as i32) / 2;
        canvas.draw_canvas(&tc, tx, item_y + (4.0 * scale) as i32);
    }

    // Border
    canvas.stroke_rounded_rect(
        dropdown_x as f32,
        dropdown_y as f32,
        dropdown_w as f32,
        dropdown_h as f32,
        6.0 * scale,
        colors.input_border,
        1.0,
    );
}

fn get_dropdown_hover(
    dropdown: DropdownState,
    mouse_x: i32,
    mouse_y: i32,
    calendar_x: i32,
    calendar_y: i32,
    scale: f32,
) -> Option<usize> {
    let header_height = (BASE_HEADER_HEIGHT as f32 * scale) as u32;
    let dropdown_item_height = (BASE_DROPDOWN_ITEM_HEIGHT as f32 * scale) as u32;

    let dropdown_y = calendar_y + header_height as i32;

    match dropdown {
        DropdownState::Month => {
            let dropdown_x = calendar_x + (30.0 * scale) as i32;
            let dropdown_w = (100.0 * scale) as i32;
            let dropdown_h = (12 * dropdown_item_height) as i32;

            if mouse_x >= dropdown_x
                && mouse_x < dropdown_x + dropdown_w
                && mouse_y >= dropdown_y
                && mouse_y < dropdown_y + dropdown_h
            {
                let idx = (mouse_y - dropdown_y) / dropdown_item_height as i32;
                return Some(idx as usize);
            }
        }
        DropdownState::Year => {
            let dropdown_x = calendar_x + (100.0 * scale) as i32;
            let dropdown_w = (70.0 * scale) as i32;
            let visible_years = 11u32;
            let dropdown_h = (visible_years * dropdown_item_height) as i32;

            if mouse_x >= dropdown_x
                && mouse_x < dropdown_x + dropdown_w
                && mouse_y >= dropdown_y
                && mouse_y < dropdown_y + dropdown_h
            {
                let idx = (mouse_y - dropdown_y) / dropdown_item_height as i32;
                return Some(idx as usize);
            }
        }
        DropdownState::None => {}
    }
    None
}

impl Default for CalendarBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Horizontal positions of the header controls, shared by drawing and hit-testing.
struct HeaderLayout {
    prev_arrow_x: i32,
    prev_arrow_end: i32,
    month_x: i32,
    month_end: i32,
    year_x: i32,
    year_end: i32,
    today_x: i32,
    next_arrow_start: i32,
    next_arrow_x: i32,
}

fn header_layout(
    calendar_x: i32,
    grid_width: u32,
    scale: f32,
    month_width: u32,
    year_width: u32,
    today_width: u32,
) -> HeaderLayout {
    let px = |base: f32| (base * scale) as i32;
    let right = calendar_x + grid_width as i32;
    let month_x = calendar_x + px(35.0);
    let year_x = month_x + month_width as i32 + px(8.0);
    let next_arrow_start = right - px(24.0);
    HeaderLayout {
        prev_arrow_x: calendar_x + px(10.0),
        prev_arrow_end: calendar_x + px(28.0),
        month_x,
        month_end: month_x + month_width as i32 + px(5.0),
        year_x,
        year_end: year_x + year_width as i32 + px(5.0),
        today_x: next_arrow_start - today_width as i32 - px(8.0),
        next_arrow_start,
        next_arrow_x: right - px(18.0),
    }
}

/// Steps back one month, staying at January of year 1 rather than going below it.
fn prev_month(year: u32, month: u32) -> (u32, u32) {
    if month > 1 {
        (year, month - 1)
    } else if year > 1 {
        (year - 1, 12)
    } else {
        (year, month)
    }
}

/// Clamps `day` into the valid range for the given month.
fn clamp_day(year: u32, month: u32, day: u32) -> u32 {
    day.clamp(1, days_in_month(year, month))
}

/// Get current local date as (year, month, day).
fn current_date() -> (u32, u32, u32) {
    unsafe {
        let now = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&raw const now, &raw mut tm);
        (
            (tm.tm_year + 1900) as u32,
            (tm.tm_mon + 1) as u32,
            tm.tm_mday as u32,
        )
    }
}

fn is_leap_year(year: u32) -> bool {
    (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
}

fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        1 => 31,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        3 => 31,
        4 => 30,
        5 => 31,
        6 => 30,
        7 => 31,
        8 => 31,
        9 => 30,
        10 => 31,
        11 => 30,
        12 => 31,
        _ => 30,
    }
}

/// Get the day of week (0=Sunday) for the first day of the month.
/// The day of `year`/`month` drawn in the grid cell under `point`, for a
/// grid whose top-left corner is `origin`.
fn day_at(
    year: u32,
    month: u32,
    (x, y): (i32, i32),
    (grid_x, grid_y): (i32, i32),
    cell_size: u32,
) -> Option<u32> {
    let size = cell_size as i32;
    if x < grid_x || x >= grid_x + size * 7 || y < grid_y || y >= grid_y + size * 6 {
        return None;
    }
    let cell = (y - grid_y) / size * 7 + (x - grid_x) / size;
    let day = cell - first_day_of_month(year, month) as i32 + 1;
    (1..=days_in_month(year, month) as i32)
        .contains(&day)
        .then_some(day as u32)
}

fn first_day_of_month(year: u32, month: u32) -> u32 {
    // Zeller's congruence (adjusted for Sunday=0)
    let mut y = year as i32;
    let mut m = month as i32;

    if m < 3 {
        m += 12;
        y -= 1;
    }

    let k = y % 100;
    let j = y / 100;

    let h = (1 + (13 * (m + 1)) / 5 + k + k / 4 + j / 4 - 2 * j) % 7;
    ((h + 6) % 7) as u32 // Convert to Sunday=0
}

fn month_name(month: u32) -> &'static str {
    match month {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        12 => "December",
        _ => "Unknown",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        backend::scripted::{first_frame, key, move_to, press, release, script},
        ui::{KEY_DOWN, KEY_RETURN, KEY_RIGHT},
    };

    #[test]
    fn labels_replace_ok_and_cancel() {
        let plain = first_frame(|| CalendarBuilder::new().year(2027).month(1).day(1).show());
        let ok = first_frame(|| {
            CalendarBuilder::new()
                .year(2027)
                .month(1)
                .day(1)
                .ok_label("Go")
                .show()
        });
        let cancel = first_frame(|| {
            CalendarBuilder::new()
                .year(2027)
                .month(1)
                .day(1)
                .cancel_label("Stop")
                .show()
        });
        let empty = first_frame(|| {
            CalendarBuilder::new()
                .year(2027)
                .month(1)
                .day(1)
                .ok_label("")
                .show()
        });
        assert_ne!(plain, ok);
        assert_ne!(plain, cancel);
        assert_eq!(plain, empty);
    }

    #[test]
    fn queued_keys_all_move_the_day() {
        let mut batch = vec![key(KEY_RIGHT); 5];
        batch.push(key(KEY_RETURN));
        script(vec![batch]);
        let result = CalendarBuilder::new()
            .year(2027)
            .month(1)
            .day(1)
            .show()
            .unwrap();
        assert!(matches!(
            result,
            CalendarResult::Selected {
                year: 2027,
                month: 1,
                day: 6
            }
        ));
    }

    /// The centre of the grid cell showing `day` at scale 1.0, with no text.
    fn day_point(year: u32, month: u32, day: u32) -> (i32, i32) {
        let cell = first_day_of_month(year, month) + day - 1;
        let grid_y = BASE_PADDING + BASE_HEADER_HEIGHT + BASE_DAY_HEADER_HEIGHT;
        let x = BASE_PADDING + cell % 7 * BASE_CELL_SIZE + BASE_CELL_SIZE / 2;
        let y = grid_y + cell / 7 * BASE_CELL_SIZE + BASE_CELL_SIZE / 2;
        (x as i32, y as i32)
    }

    #[test]
    fn click_after_a_month_change_picks_the_day_under_the_pointer() {
        let (x, y) = day_point(2027, 1, 31);
        script(vec![
            vec![move_to(x, y)],
            vec![key(KEY_DOWN)],
            vec![press()],
            vec![release()],
            vec![key(KEY_RETURN)],
        ]);
        let result = CalendarBuilder::new()
            .year(2027)
            .month(1)
            .day(31)
            .show()
            .unwrap();
        let expected = day_at(
            2027,
            2,
            (x, y),
            (
                BASE_PADDING as i32,
                (BASE_PADDING + BASE_HEADER_HEIGHT + BASE_DAY_HEADER_HEIGHT) as i32,
            ),
            BASE_CELL_SIZE,
        )
        .unwrap_or(7);
        assert!(matches!(
            result,
            CalendarResult::Selected { year: 2027, month: 2, day } if day == expected
        ));
    }

    #[test]
    fn day_at_ignores_cells_outside_the_month() {
        let origin = (0, 0);
        let first = first_day_of_month(2027, 2) as i32;
        assert_eq!(day_at(2027, 2, (first * 36 + 1, 1), origin, 36), Some(1));
        assert_eq!(day_at(2027, 2, (6 * 36 + 1, 5 * 36 + 1), origin, 36), None);
        assert_eq!(day_at(2027, 2, (-1, 1), origin, 36), None);
    }

    #[test]
    fn clamp_day_respects_month_length() {
        assert_eq!(clamp_day(2026, 2, 31), 28);
        assert_eq!(clamp_day(2024, 2, 31), 29);
        assert_eq!(clamp_day(2026, 4, 31), 30);
        assert_eq!(clamp_day(2026, 1, 31), 31);
        assert_eq!(clamp_day(2026, 1, 0), 1);
    }

    #[test]
    fn prev_month_never_goes_below_year_one() {
        assert_eq!(prev_month(2026, 3), (2026, 2));
        assert_eq!(prev_month(2026, 1), (2025, 12));
        assert_eq!(prev_month(1, 1), (1, 1));
        assert_eq!(prev_month(0, 1), (0, 1));
    }

    #[test]
    fn header_layout_scales_with_hidpi() {
        let one = header_layout(16, 252, 1.0, 60, 30, 38);
        let two = header_layout(32, 504, 2.0, 120, 60, 76);
        assert_eq!(one.prev_arrow_end, 16 + 28);
        assert_eq!(one.month_x, 16 + 35);
        assert_eq!(one.next_arrow_start, 16 + 252 - 24);
        assert_eq!(one.today_x, 16 + 252 - 24 - 38 - 8);
        assert_eq!(two.prev_arrow_end, 32 + 56);
        assert_eq!(two.month_x, 32 + 70);
        assert_eq!(two.year_x, 32 + 70 + 120 + 16);
        assert_eq!(two.next_arrow_start, 32 + 504 - 48);
        assert_eq!(two.today_x, 32 + 504 - 48 - 76 - 16);

        for l in [one, two] {
            assert!(l.prev_arrow_x < l.prev_arrow_end);
            assert!(l.prev_arrow_end <= l.month_x);
            assert!(l.month_x < l.month_end);
            assert!(l.month_end <= l.year_x + 5);
            assert!(l.year_x < l.year_end);
            assert!(l.year_end <= l.today_x);
            assert!(l.today_x < l.next_arrow_start);
            assert!(l.next_arrow_start <= l.next_arrow_x);
        }
    }
}
