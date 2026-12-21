//! zenity-rs - Display simple GUI dialogs from the command line.

use std::{io::IsTerminal, process::ExitCode};

use lexopt::prelude::*;
use zenity_rs::{
    ButtonPreset, CalendarResult, EntryResult, FileSelectResult, FormsResult, Icon, ListResult,
    ScaleResult, TextInfoResult, calendar, entry, file_select, forms, list, message, password,
    progress, scale, text_info,
};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn handle_message_result(
    result: zenity_rs::DialogResult,
    preset_count: usize,
    extra_buttons: &[String],
) -> i32 {
    match result {
        zenity_rs::DialogResult::Button(idx) => {
            // DialogResult::Button(idx) is in user-specified order: preset
            // buttons first, then extra buttons (ui/message.rs maps the
            // reversed display layout back via original_index). With --switch
            // there are no preset buttons, so preset_count is 0.
            if idx >= preset_count {
                // Extra button clicked - print its label like original zenity
                if let Some(label) = extra_buttons.get(idx - preset_count) {
                    println!("{label}");
                }
                1
            } else {
                // Preset button: first is OK/Yes -> 0, others (Cancel/No) -> 1
                if idx == 0 { 0 } else { 1 }
            }
        }
        zenity_rs::DialogResult::Closed => 1,
        zenity_rs::DialogResult::Timeout => 5,
    }
}

/// Read the dialog text from stdin, stripping trailing newlines so the result
/// matches what shell command substitution (`$(cat <<EOF ... EOF)`) would have
/// produced.
fn read_stdin_text() -> String {
    use std::io::Read;
    let mut buf = String::new();
    if std::io::stdin().read_to_string(&mut buf).is_ok() {
        while buf.ends_with('\n') || buf.ends_with('\r') {
            buf.pop();
        }
    }
    buf
}

fn get_icon(icon_name: &Option<String>, default: Icon) -> Icon {
    match icon_name {
        None => default,
        Some(name) => Icon::from_name(name).unwrap_or(default),
    }
}

/// Applies `--ok-label` and `--cancel-label` on top of the dialog's default
/// buttons, so overriding one label keeps the other button.
fn get_button_preset(
    ok_label: &str,
    cancel_label: &str,
    switch_mode: bool,
    default: ButtonPreset,
) -> ButtonPreset {
    if switch_mode {
        return ButtonPreset::Empty;
    }
    if ok_label.is_empty() && cancel_label.is_empty() {
        return default;
    }
    let mut labels = default.labels();
    if !ok_label.is_empty() {
        match labels.first_mut() {
            Some(first) => *first = ok_label.to_string(),
            None => labels.push(ok_label.to_string()),
        }
    }
    if !cancel_label.is_empty() {
        match labels.get_mut(1) {
            Some(second) => *second = cancel_label.to_string(),
            None => labels.push(cancel_label.to_string()),
        }
    }
    ButtonPreset::Custom(labels)
}

/// Message dialog options shared by every `--info`/`--warning`/`--error`/`--question` run.
struct MessageOptions<'a> {
    timeout: Option<u32>,
    width: Option<u32>,
    height: Option<u32>,
    no_wrap: bool,
    no_markup: bool,
    ellipsize: bool,
    switch_mode: bool,
    extra_buttons: &'a [String],
}

fn apply_message_options(
    builder: zenity_rs::MessageBuilder,
    options: MessageOptions<'_>,
) -> zenity_rs::MessageBuilder {
    let MessageOptions {
        timeout,
        width,
        height,
        no_wrap,
        no_markup,
        ellipsize,
        switch_mode,
        extra_buttons,
    } = options;
    let mut builder = builder;
    if let Some(t) = timeout {
        builder = builder.timeout(t);
    }
    if let Some(w) = width {
        builder = builder.width(w);
    }
    if let Some(h) = height {
        builder = builder.height(h);
    }
    if no_wrap {
        builder = builder.no_wrap(true);
    }
    if no_markup {
        builder = builder.no_markup(true);
    }
    if ellipsize {
        builder = builder.ellipsize(true);
    }
    if switch_mode {
        builder = builder.switch(true);
    }
    for btn in extra_buttons {
        builder = builder.extra_button(btn);
    }
    builder
}

/// Exit code for anything that went wrong, whether the arguments were unusable
/// or the dialog could not run.
const EXIT_ERROR: i32 = 255;

/// The message zenity prints for any unusable option.
fn usage_error() -> i32 {
    eprintln!("This option is not available. Please see --help for all possible usages.");
    EXIT_ERROR
}

/// Parses an X11 window ID, in hex with a `0x` prefix or in decimal.
fn parse_window_id(value: &str) -> Result<u32, std::num::ParseIntError> {
    match value
        .strip_prefix("0x")
        .or_else(|| value.strip_prefix("0X"))
    {
        Some(hex) => u32::from_str_radix(hex, 16),
        None => value.parse(),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code as u8),
        Err(e) => {
            eprintln!("zenity-rs: {e}");
            ExitCode::from(EXIT_ERROR as u8)
        }
    }
}

fn run() -> Result<i32, Box<dyn std::error::Error>> {
    let mut parser = lexopt::Parser::from_env();

    // Global options
    let mut title = String::new();
    let mut text = String::new();
    // Whether --text (or a positional text value) was explicitly provided.
    // When it was not, message-style dialogs fall back to reading stdin.
    let mut text_explicit = false;
    let mut entry_text = String::new();
    let mut timeout: Option<u32> = None;
    let mut hide_text = false;
    let mut auto_scroll = false;
    let mut width: Option<u32> = None;
    let mut height: Option<u32> = None;
    let mut no_wrap = false;

    // Window identity
    let mut app_id: Option<String> = None;
    let mut wm_class: Option<String> = None;
    let mut wm_name: Option<String> = None;
    let mut attach: Option<u32> = None;
    let mut modal = false;

    // Shared options (for list, forms, file-selector)
    let mut separator = String::from("|");
    let mut multiple_mode = false;

    // Progress options
    let mut percentage: u32 = 0;
    let mut pulsate = false;
    let mut auto_close = false;
    let mut auto_kill = false;
    let mut no_cancel = false;
    let mut time_remaining = false;

    // File selection options
    let mut directory_mode = false;
    let mut save_mode = false;
    let mut filename = String::new();
    let mut file_filters: Vec<zenity_rs::FileFilter> = Vec::new();

    // List options
    let mut columns: Vec<String> = Vec::new();
    let mut list_values: Vec<String> = Vec::new();
    let mut checklist = false;
    let mut radiolist = false;
    let mut hidden_columns: Vec<usize> = Vec::new();
    let mut hide_header = false;

    // Calendar options
    let mut cal_year: Option<u32> = None;
    let mut cal_month: Option<u32> = None;
    let mut cal_day: Option<u32> = None;

    // Text info options
    let mut checkbox_text = String::new();

    // Scale options
    let mut scale_value: i32 = 0;
    let mut scale_min: i32 = 0;
    let mut scale_max: i32 = 100;
    let mut scale_step: i32 = 1;
    let mut hide_value = false;

    // Forms options
    let mut form_fields: Vec<(bool, String)> = Vec::new();

    // Message dialog options
    let mut icon_name: Option<String> = None;
    let mut no_markup = false;
    let mut ellipsize = false;
    let mut switch_mode = false;
    let mut extra_buttons: Vec<String> = Vec::new();
    let mut ok_label = String::new();
    let mut cancel_label = String::new();

    // Dialog type
    let mut dialog_type: Option<DialogType> = None;

    // zenity answers every unusable option the same way, so the whole parse
    // runs in one place and any failure inside it lands on the same exit.
    let parsed = (|| -> Result<Option<i32>, Box<dyn std::error::Error>> {
        while let Some(arg) = parser.next()? {
            match arg {
                Long("help") | Short('h') => {
                    print_help();
                    return Ok(Some(0));
                }
                Long("version") => {
                    println!("{VERSION}");
                    return Ok(Some(0));
                }

                // Dialog types
                Long("info") => dialog_type = Some(DialogType::Info),
                Long("warning") => dialog_type = Some(DialogType::Warning),
                Long("error") => dialog_type = Some(DialogType::Error),
                Long("question") => dialog_type = Some(DialogType::Question),
                Long("entry") => dialog_type = Some(DialogType::Entry),
                Long("password") => dialog_type = Some(DialogType::Password),
                Long("progress") => dialog_type = Some(DialogType::Progress),
                Long("file-selection") => dialog_type = Some(DialogType::FileSelection),
                Long("list") => dialog_type = Some(DialogType::List),
                Long("calendar") => dialog_type = Some(DialogType::Calendar),
                Long("text-info") => dialog_type = Some(DialogType::TextInfo),
                Long("scale") => dialog_type = Some(DialogType::Scale),
                Long("forms") => dialog_type = Some(DialogType::Forms),

                // Common options
                Long("title") => title = parser.value()?.string()?,
                Long("text") => {
                    text = parser.value()?.string()?;
                    text_explicit = true;
                }
                Long("entry-text") => entry_text = parser.value()?.string()?,
                Long("hide-text") => hide_text = true,
                Long("timeout") => timeout = Some(parser.value()?.string()?.parse()?),
                Long("width") => width = Some(parser.value()?.string()?.parse()?),
                Long("height") => height = Some(parser.value()?.string()?.parse()?),
                Long("no-wrap") => no_wrap = true,
                Long("no-markup") => no_markup = true,
                Long("ellipsize") => ellipsize = true,
                Long("icon-name") | Long("icon") | Long("window-icon") => {
                    icon_name = Some(parser.value()?.string()?)
                }
                Long("switch") => switch_mode = true,
                Long("extra-button") => extra_buttons.push(parser.value()?.string()?),
                Long("ok-label") => ok_label = parser.value()?.string()?,
                Long("cancel-label") => cancel_label = parser.value()?.string()?,
                Long("separator") => separator = parser.value()?.string()?,
                Long("app-id") => app_id = Some(parser.value()?.string()?),
                // GDK options from GTK2/GTK3, kept for compatibility. They set
                // one half of X11 WM_CLASS and stand in for --app-id on Wayland.
                Long("class") => wm_class = Some(parser.value()?.string()?),
                Long("name") => wm_name = Some(parser.value()?.string()?),
                Long("modal") => modal = true,
                Long("attach") => attach = Some(parse_window_id(&parser.value()?.string()?)?),

                // Progress options
                Long("percentage") => percentage = parser.value()?.string()?.parse()?,
                Long("pulsate") => pulsate = true,
                Long("auto-close") => auto_close = true,
                Long("auto-kill") => auto_kill = true,
                Long("no-cancel") => no_cancel = true,
                Long("time-remaining") => time_remaining = true,

                // File selection options
                Long("directory") => directory_mode = true,
                Long("save") => save_mode = true,
                Long("multiple") => {
                    multiple_mode = true;
                }
                Long("filename") => filename = parser.value()?.string()?,
                Long("confirm-overwrite") => {
                    // Deprecated option, accepted for compatibility only
                }
                Long("file-filter") => {
                    let filter_spec = parser.value()?.string()?;
                    // Parse "Name | Pattern1 Pattern2 Pattern3" format
                    if let Some((name, patterns_str)) = filter_spec.split_once('|') {
                        let name = name.trim().to_string();
                        // Split patterns by whitespace and filter empty strings
                        let patterns: Vec<String> = patterns_str
                            .split_whitespace()
                            .filter(|s| !s.is_empty())
                            .map(|s| s.to_string())
                            .collect();
                        file_filters.push(zenity_rs::FileFilter {
                            name,
                            patterns,
                        });
                    } else {
                        // Just pattern provided, use it as both name and single pattern
                        file_filters.push(zenity_rs::FileFilter {
                            name: filter_spec.clone(),
                            patterns: vec![filter_spec],
                        });
                    }
                }

                // List options
                Long("column") => columns.push(parser.value()?.string()?),
                Long("checklist") => checklist = true,
                Long("radiolist") => radiolist = true,
                Long("hide-column") => hidden_columns.push(parser.value()?.string()?.parse()?),
                Long("hide-header") => hide_header = true,

                // Calendar options
                Long("year") => cal_year = Some(parser.value()?.string()?.parse()?),
                Long("month") => cal_month = Some(parser.value()?.string()?.parse()?),
                Long("day") => cal_day = Some(parser.value()?.string()?.parse()?),

                // Text info options
                Long("checkbox") => checkbox_text = parser.value()?.string()?,

                // Scale options
                Long("value") => scale_value = parser.value()?.string()?.parse()?,
                Long("min-value") => scale_min = parser.value()?.string()?.parse()?,
                Long("max-value") => scale_max = parser.value()?.string()?.parse()?,
                Long("step") => scale_step = parser.value()?.string()?.parse()?,
                Long("hide-value") => hide_value = true,

                // Forms options
                Long("add-entry") => form_fields.push((false, parser.value()?.string()?)),
                Long("add-password") => form_fields.push((true, parser.value()?.string()?)),

                Long("auto-scroll") => auto_scroll = true,

                // Accepted for zenity compatibility but not yet honored. They
                // are real zenity options, so rejecting them would fail scripts
                // that pass them; their values are consumed and dropped.
                Long("editable") | Long("print-partial") => {}
                Long("print-column") | Long("date-format") | Long("forms-date-format") => {
                    let _ = parser.value()?;
                }

                Value(val) => {
                    // Positional arguments - for list dialog these are row values
                    if dialog_type == Some(DialogType::List) {
                        list_values.push(val.string()?);
                    } else if text.is_empty() {
                        text = val.string()?;
                        text_explicit = true;
                    }
                }

                _ => return Ok(Some(usage_error())),
            }
        }
        Ok(None)
    })();

    match parsed {
        Ok(Some(code)) => return Ok(code),
        Ok(None) => {}
        Err(_) => return Ok(usage_error()),
    }

    // Window identity. Values are taken as-is; no validation is done so
    // simple names work for taskbar/desktop-file matching too.
    if let Some(id) = app_id {
        zenity_rs::set_app_id(id);
    }
    if let Some(class) = wm_class {
        zenity_rs::set_wm_class(class);
    }
    if let Some(name) = wm_name {
        zenity_rs::set_wm_class_instance(name);
    }
    if let Some(xid) = attach {
        zenity_rs::set_parent_window(xid);
    }
    if modal {
        zenity_rs::set_modal(true);
    }

    // Resolved after parsing so the flag works on either side of --entry
    if hide_text && dialog_type == Some(DialogType::Entry) {
        dialog_type = Some(DialogType::Password);
    }

    let dialog_type = match dialog_type {
        Some(dt) => dt,
        None => {
            print_help();
            return Ok(0);
        }
    };

    // When --text is not given and stdin is piped (e.g. a heredoc or another
    // command's output), read the dialog text from stdin. This lets scripts
    // write `zenity-rs --warning <<EOF ... EOF` instead of
    // `zenity-rs --warning --text="$(cat <<EOF ... EOF)"`.
    //
    // Progress, list, and text-info already consume stdin for their own data,
    // so they are excluded.
    if !text_explicit
        && !matches!(
            dialog_type,
            DialogType::Progress | DialogType::List | DialogType::TextInfo
        )
        && !std::io::stdin().is_terminal()
    {
        text = read_stdin_text();
    }

    // Build and show the dialog
    match dialog_type {
        DialogType::Info | DialogType::Warning | DialogType::Error | DialogType::Question => {
            let (default_title, default_icon, default_preset) = match dialog_type {
                DialogType::Info => ("Information", Icon::Info, ButtonPreset::Ok),
                DialogType::Warning => ("Warning", Icon::Warning, ButtonPreset::Ok),
                DialogType::Error => ("Error", Icon::Error, ButtonPreset::Ok),
                _ => ("Question", Icon::Question, ButtonPreset::YesNo),
            };
            let preset = get_button_preset(&ok_label, &cancel_label, switch_mode, default_preset);
            let preset_count = preset.len();
            let builder = message()
                .title(if title.is_empty() {
                    default_title
                } else {
                    &title
                })
                .text(&text)
                .icon(get_icon(&icon_name, default_icon))
                .buttons(preset);
            let builder = apply_message_options(
                builder,
                MessageOptions {
                    timeout,
                    width,
                    height,
                    no_wrap,
                    no_markup,
                    ellipsize,
                    switch_mode,
                    extra_buttons: &extra_buttons,
                },
            );
            let result = builder.show()?;
            Ok(handle_message_result(result, preset_count, &extra_buttons))
        }
        DialogType::Entry => {
            let mut builder = entry()
                .title(if title.is_empty() { "Entry" } else { &title })
                .text(&text)
                .entry_text(&entry_text)
                .ok_label(&ok_label)
                .cancel_label(&cancel_label);
            if let Some(t) = timeout {
                builder = builder.timeout(t);
            }
            if let Some(w) = width {
                builder = builder.width(w);
            }
            if let Some(h) = height {
                builder = builder.height(h);
            }
            let result = builder.show()?;
            Ok(handle_entry_result(result))
        }
        DialogType::Password => {
            let mut builder = password()
                .title(if title.is_empty() { "Password" } else { &title })
                .text(&text)
                .ok_label(&ok_label)
                .cancel_label(&cancel_label);
            if let Some(t) = timeout {
                builder = builder.timeout(t);
            }
            if let Some(w) = width {
                builder = builder.width(w);
            }
            if let Some(h) = height {
                builder = builder.height(h);
            }
            let result = builder.show()?;
            Ok(handle_entry_result(result))
        }
        DialogType::Progress => {
            let mut builder = progress()
                .title(if title.is_empty() { "Progress" } else { &title })
                .text(&text)
                .percentage(percentage)
                .pulsate(pulsate)
                .auto_close(auto_close)
                .auto_kill(auto_kill)
                .no_cancel(no_cancel)
                .time_remaining(time_remaining);
            if let Some(t) = timeout {
                builder = builder.timeout(t);
            }
            if let Some(w) = width {
                builder = builder.width(w);
            }
            if let Some(h) = height {
                builder = builder.height(h);
            }
            let result = builder.show()?;
            Ok(result.exit_code())
        }
        DialogType::FileSelection => {
            let mut builder = file_select()
                .ok_label(&ok_label)
                .cancel_label(&cancel_label);
            if !title.is_empty() {
                builder = builder.title(&title);
            }
            builder = builder
                .directory(directory_mode)
                .save(save_mode)
                .multiple(multiple_mode)
                .separator(&separator);
            if !filename.is_empty() {
                builder = builder.filename(&filename);
            }
            for filter in file_filters {
                builder = builder.add_filter(filter);
            }
            if let Some(t) = timeout {
                builder = builder.timeout(t);
            }
            if let Some(w) = width {
                builder = builder.width(w);
            }
            if let Some(h) = height {
                builder = builder.height(h);
            }
            let result = builder.show()?;
            Ok(handle_file_select_result(result, &separator))
        }
        DialogType::List => {
            let mut builder = list().ok_label(&ok_label).cancel_label(&cancel_label);
            if !title.is_empty() {
                builder = builder.title(&title);
            }
            if !text.is_empty() {
                builder = builder.text(&text);
            }
            for col in &columns {
                builder = builder.column(col);
            }
            if checklist {
                builder = builder.checklist();
            } else if radiolist {
                builder = builder.radiolist();
            } else if multiple_mode {
                builder = builder.multiple();
            }
            for col in &hidden_columns {
                builder = builder.hide_column(*col);
            }
            if hide_header {
                builder = builder.hide_header();
            }

            // Determine column count for rows
            let num_columns = columns.len().max(1);

            // Build rows from list_values based on column count
            for chunk in list_values.chunks(num_columns) {
                builder = builder.row(chunk.to_vec());
            }

            // Read additional rows from stdin if data is being piped
            // Zenity format: each line is one column value, multiple lines form one row
            if !std::io::stdin().is_terminal() {
                use std::io::{self, BufRead};
                let stdin = io::stdin();
                let mut row = Vec::with_capacity(num_columns);
                for line in stdin.lock().lines().map_while(Result::ok) {
                    row.push(line);
                    if row.len() == num_columns {
                        builder = builder.row(std::mem::take(&mut row));
                        row.reserve(num_columns);
                    }
                }
                if !row.is_empty() {
                    builder = builder.row(row);
                }
            }

            if let Some(t) = timeout {
                builder = builder.timeout(t);
            }
            if let Some(w) = width {
                builder = builder.width(w);
            }
            if let Some(h) = height {
                builder = builder.height(h);
            }
            let result = builder.show()?;
            Ok(handle_list_result(result, &separator))
        }
        DialogType::Calendar => {
            let mut builder = calendar().ok_label(&ok_label).cancel_label(&cancel_label);
            if !title.is_empty() {
                builder = builder.title(&title);
            }
            if !text.is_empty() {
                builder = builder.text(&text);
            }
            if let Some(y) = cal_year {
                builder = builder.year(y);
            }
            if let Some(m) = cal_month {
                builder = builder.month(m);
            }
            if let Some(d) = cal_day {
                builder = builder.day(d);
            }
            if let Some(t) = timeout {
                builder = builder.timeout(t);
            }
            if let Some(w) = width {
                builder = builder.width(w);
            }
            if let Some(h) = height {
                builder = builder.height(h);
            }
            let result = builder.show()?;
            Ok(handle_calendar_result(result))
        }
        DialogType::TextInfo => {
            let mut builder = text_info().ok_label(&ok_label).cancel_label(&cancel_label);
            if !title.is_empty() {
                builder = builder.title(&title);
            }
            if !filename.is_empty() {
                builder = builder.filename(&filename);
            }
            let has_checkbox = !checkbox_text.is_empty();
            if has_checkbox {
                builder = builder.checkbox(&checkbox_text);
            }
            if auto_scroll {
                builder = builder.auto_scroll(true);
            }
            if let Some(t) = timeout {
                builder = builder.timeout(t);
            }
            if let Some(w) = width {
                builder = builder.width(w);
            }
            if let Some(h) = height {
                builder = builder.height(h);
            }
            let result = builder.show()?;
            Ok(handle_text_info_result(result, has_checkbox))
        }
        DialogType::Scale => {
            let mut builder = scale().ok_label(&ok_label).cancel_label(&cancel_label);
            if !title.is_empty() {
                builder = builder.title(&title);
            }
            if !text.is_empty() {
                builder = builder.text(&text);
            }
            builder = builder
                .value(scale_value)
                .min_value(scale_min)
                .max_value(scale_max)
                .step(scale_step)
                .hide_value(hide_value);
            if let Some(t) = timeout {
                builder = builder.timeout(t);
            }
            if let Some(w) = width {
                builder = builder.width(w);
            }
            if let Some(h) = height {
                builder = builder.height(h);
            }
            let result = builder.show()?;
            Ok(handle_scale_result(result))
        }
        DialogType::Forms => {
            let mut builder = forms().ok_label(&ok_label).cancel_label(&cancel_label);
            if !title.is_empty() {
                builder = builder.title(&title);
            }
            if !text.is_empty() {
                builder = builder.text(&text);
            }
            for (is_password, label) in &form_fields {
                builder = if *is_password {
                    builder.add_password(label)
                } else {
                    builder.add_entry(label)
                };
            }
            builder = builder.separator(&separator);
            if let Some(t) = timeout {
                builder = builder.timeout(t);
            }
            if let Some(w) = width {
                builder = builder.width(w);
            }
            if let Some(h) = height {
                builder = builder.height(h);
            }
            let result = builder.show()?;
            Ok(handle_forms_result(result, &separator))
        }
    }
}

fn handle_list_result(result: ListResult, separator: &str) -> i32 {
    if let ListResult::Selected(items) = &result {
        println!("{}", items.join(separator));
    }
    result.exit_code()
}

fn handle_calendar_result(result: CalendarResult) -> i32 {
    if let CalendarResult::Selected {
        year,
        month,
        day,
    } = &result
    {
        println!("{year:04}-{month:02}-{day:02}");
    }
    result.exit_code()
}

fn handle_file_select_result(result: FileSelectResult, separator: &str) -> i32 {
    match &result {
        FileSelectResult::Timeout => {}
        FileSelectResult::Selected(path) => println!("{}", path.display()),
        FileSelectResult::SelectedMultiple(paths) => {
            println!(
                "{}",
                paths
                    .iter()
                    .map(|p| p.display().to_string())
                    .collect::<Vec<_>>()
                    .join(separator)
            )
        }
        FileSelectResult::Cancelled | FileSelectResult::Closed => {}
    }
    result.exit_code()
}

fn handle_entry_result(result: EntryResult) -> i32 {
    if let EntryResult::Text(text) = &result {
        println!("{text}");
    }
    result.exit_code()
}

/// Unlike the other handlers this cannot defer to `TextInfoResult::exit_code`:
/// an unchecked checkbox only means failure when `--checkbox` was actually
/// passed, which the dialog result alone does not record.
fn handle_text_info_result(result: TextInfoResult, has_checkbox: bool) -> i32 {
    match result {
        TextInfoResult::Timeout => 5,
        TextInfoResult::Ok {
            checkbox_checked,
        } => {
            if has_checkbox && !checkbox_checked {
                1
            } else {
                0
            }
        }
        TextInfoResult::Cancelled | TextInfoResult::Closed => 1,
    }
}

fn handle_scale_result(result: ScaleResult) -> i32 {
    if let ScaleResult::Value(v) = &result {
        println!("{v}");
    }
    result.exit_code()
}

fn handle_forms_result(result: FormsResult, separator: &str) -> i32 {
    if let FormsResult::Values(values) = &result {
        println!("{}", values.join(separator));
    }
    result.exit_code()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DialogType {
    Info,
    Warning,
    Error,
    Question,
    Entry,
    Password,
    Progress,
    FileSelection,
    List,
    Calendar,
    TextInfo,
    Scale,
    Forms,
}

fn print_help() {
    println!(
        r#"zenity-rs {VERSION} - Display simple GUI dialogs from the command line

USAGE:
    zenity-rs --<dialog-type> [OPTIONS] [VALUES...]

  COMMON OPTIONS:
    --title=TEXT          Set the dialog title
    --text=TEXT           Set the dialog text/prompt
                          (if omitted, read from stdin when piped)
    --width=N             Set the dialog width (minimum when --no-wrap is used)
    --height=N            Set the dialog height
    --no-wrap             Do not wrap text (width becomes minimum, content can expand)
    --icon=ICON           Set the icon name (e.g., dialog-information, dialog-warning)
    --ok-label=TEXT       Set the label of the OK button
    --cancel-label=TEXT   Set the label of the Cancel button
    --extra-button=TEXT   Add an extra button (outputs label text, exit code 1)
    --switch              Suppress OK/Cancel buttons, only show extra buttons
    --no-markup           Do not enable pango markup (for compatibility)
    --ellipsize           Enable ellipsizing in dialog text (for compatibility)
    --app-id=ID           Set the application identifier (WM_CLASS on X11, app_id on Wayland)
    --class=CLASS         Set the WM_CLASS class on X11, app_id on Wayland (for compatibility)
    --name=NAME           Set the WM_CLASS name on X11, app_id on Wayland (for compatibility)
    --attach=WINDOW       Keep the dialog above an X11 window (hex or decimal ID)
    --modal               Mark the dialog as modal on X11, ignored on Wayland
    -h, --help            Print this help message
    --version             Print version information

  DIALOG TYPES AND OPTIONS:

  Message Dialogs:
    --info                Display an information dialog
    --warning             Display a warning dialog
    --error               Display an error dialog
    --question            Display a question dialog (Yes/No)
      --timeout=N         Auto-close after N seconds (exit code 5)
      --no-wrap           Do not wrap text (width becomes minimum, content can expand)
      --icon=ICON         Set the icon name (also accepts --icon-name and --window-icon for compatibility)
      --switch            Only show extra buttons (suppress OK/Cancel)
      --extra-button=TEXT Add extra buttons
      --no-markup         Do not enable pango markup (for compatibility)
      --ellipsize         Enable ellipsizing in dialog text (for compatibility)

  --entry                 Display a text entry dialog
    --entry-text=TEXT     Set default text
    --hide-text           Hide entered text (password mode)

  --password              Display a password entry dialog (same as --entry --hide-text)

  --progress              Display a progress dialog (reads percentage from stdin)
    --percentage=N        Initial progress percentage (0-100)
    --pulsate             Enable pulsating/indeterminate mode
    --auto-close          Close dialog when progress reaches 100%
    --auto-kill           Kill parent process if Cancel button is pressed
    --no-cancel           Hide Cancel button
    --time-remaining      Show estimated time remaining

  --file-selection      Display a file selection dialog
    --directory       Select directories only
    --save            Save mode (allows entering new filename)
    --multiple        Allow multiple file selection
    --separator=TEXT  Output separator for multiple files (default: space)
    --filename=TEXT   Default filename/path
    --file-filter=SPEC Add file filter (e.g., "*.rs" or "Video | *.mkv *.mp4")
    --confirm-overwrite Deprecated, saving always confirms a replace

  --list                Display a list selection dialog
    --column=TEXT     Add a column header (can be repeated)
    --checklist       Enable multi-select with checkboxes
    --radiolist       Enable single-select with radio buttons
    --multiple        Enable multi-select without checkboxes
    --hide-column=N   Hide column N (1-based, can be repeated)
    --hide-header     Hide the column header row
    [VALUES...]       Row values (number must match column count)

  --calendar              Display a calendar date picker
    --year=N              Initial year
    --month=N             Initial month (1-12)
    --day=N               Initial day (1-31)

  --text-info             Display scrollable text from file or stdin
    --filename=TEXT       Read text from file (otherwise reads stdin)
    --checkbox=TEXT       Add checkbox with label (for agreements)

  --scale                 Display a slider to select a numeric value
    --value=N             Initial value (default: 0)
    --min-value=N         Minimum value (default: 0)
    --max-value=N         Maximum value (default: 100)
    --step=N              Step increment (default: 1)
    --hide-value          Hide the numeric value display

  --forms                 Display a form with multiple input fields
    --add-entry=LABEL     Add a text entry field (can be repeated)
    --add-password=LABEL  Add a password field (can be repeated)
    --separator=CHAR      Output separator (default: |)

 EXAMPLES:
    zenity-rs --info --text="Operation completed"
    zenity-rs --warning <<EOF
    Multi-line warning text
    read straight from stdin
    EOF
    zenity-rs --question --text="Continue?" --timeout=10
    zenity-rs --entry --text="Enter name:" --entry-text="John"
    zenity-rs --password --text="Enter password:"
    echo "50" | zenity-rs --progress --text="Working..." --auto-close
    zenity-rs --file-selection --save --filename="output.txt"
    zenity-rs --file-selection --multiple --file-filter="*.rs" --file-filter="*.txt"
    zenity-rs --file-selection --multiple --separator="|" file1.rs file2.txt file3.rs
    zenity-rs --file-selection --file-filter="Video | *.mkv *.mp4 *.avi" --file-filter="Image | *.jpg *.png *.gif"
    zenity-rs --list --column="Name" --column="Size" file1 10KB file2 20KB
    zenity-rs --calendar --text="Select date:" --year=2024 --month=12
    zenity-rs --text-info --filename=LICENSE --checkbox="I accept"
    zenity-rs --scale --text="Volume:" --value=50 --max-value=100
    zenity-rs --forms --add-entry="Name" --add-password="Password"

EXIT CODES:
    0   OK/Yes clicked, or value selected
    1   Cancel/No clicked, dialog closed (ESC or window close), or checkbox unchecked
    5   Timeout reached
    255 Error occurred, including an unknown option or an unusable value
"#
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(ok: &str, cancel: &str, default: ButtonPreset) -> Vec<String> {
        get_button_preset(ok, cancel, false, default).labels()
    }

    #[test]
    fn label_overrides_keep_other_buttons() {
        assert_eq!(labels("", "", ButtonPreset::YesNo), ["Yes", "No"]);
        assert_eq!(labels("Go", "", ButtonPreset::YesNo), ["Go", "No"]);
        assert_eq!(labels("", "Abort", ButtonPreset::YesNo), ["Yes", "Abort"]);
        assert_eq!(
            labels("Go", "Abort", ButtonPreset::OkCancel),
            ["Go", "Abort"]
        );
        assert_eq!(labels("", "Abort", ButtonPreset::Ok), ["OK", "Abort"]);
        assert_eq!(labels("Go", "", ButtonPreset::Empty), ["Go"]);
    }

    #[test]
    fn window_ids_parse_as_hex_or_decimal() {
        assert_eq!(parse_window_id("0x3a00007"), Ok(0x3a00007));
        assert_eq!(parse_window_id("0X3A00007"), Ok(0x3a00007));
        assert_eq!(parse_window_id("60817415"), Ok(60817415));
        assert!(parse_window_id("window").is_err());
        assert!(parse_window_id("0x").is_err());
        assert!(parse_window_id("0x100000000").is_err());
    }

    #[test]
    fn switch_mode_has_no_buttons() {
        assert!(get_button_preset("Go", "Abort", true, ButtonPreset::YesNo).is_empty());
    }
}
