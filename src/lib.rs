use kawi_plugin_sdk::exports::kawi::plugin::callback_handler::{Callback, Guest as CallbackGuest};
use kawi_plugin_sdk::exports::kawi::plugin::lifecycle::Guest;
use kawi_plugin_sdk::types::{Argument, Error, Event, LineRange, SettingValue, State};
use kawi_plugin_sdk::{
    config_read, editor_decorations, editor_read, editor_signs, ui_message, ui_statusline,
    INVALID_PARAMS, STALE_REVISION,
};

mod markers;
mod visual;

use markers::{Counts, Marker};

const PROTOCOL_VERSION: u32 = 1;
const COMMAND_ID: &str = "scan";
const SHOW_SIGNS: &str = "show_signs";
const SHOW_VIRTUAL_TEXT: &str = "show_virtual_text";
const STALE_RETRY_LIMIT: usize = 2;
// Matches the host's line-range limit, so large buffers need the fewest round trips.
const CHUNK_LINES: u32 = 10_000;

struct Plugin;

impl Guest for Plugin {
    async fn init(host_protocol: u32) -> Result<(), Error> {
        if host_protocol == PROTOCOL_VERSION {
            Ok(())
        } else {
            Err(plugin_error(
                INVALID_PARAMS,
                "unsupported host protocol version",
            ))
        }
    }

    async fn invoke_command(id: String, _args: Vec<Argument>) -> Result<Argument, Error> {
        if id != COMMAND_ID {
            return Err(plugin_error(INVALID_PARAMS, "unknown command"));
        }
        match refresh() {
            Ok(counts) => {
                let message = counts.message();
                ui_message::message(&message)?;
                Ok(Argument::Text(message))
            }
            Err(error) => {
                let _ = ui_message::message(&format!("markers: {}", error.message));
                Err(error)
            }
        }
    }

    async fn on_event(event: Event) {
        if matches!(event, Event::DiagnosticsChanged(_)) {
            return;
        }
        if let Err(error) = refresh() {
            eprintln!("markers: {}", error.message);
        }
    }
}

fn refresh() -> Result<Counts, Error> {
    let mut last = None;
    for _ in 0..STALE_RETRY_LIMIT {
        match refresh_once() {
            Ok(counts) => return Ok(counts),
            Err(error) if error.code == STALE_REVISION => last = Some(error),
            Err(error) => return Err(error),
        }
    }
    Err(last.unwrap_or_else(stale_revision))
}

fn refresh_once() -> Result<Counts, Error> {
    let state = editor_read::get_state(false)?;
    let markers = collect_markers(&state)?;
    let counts = Counts::from_markers(&markers);
    publish(&state, &markers, &counts)?;
    Ok(counts)
}

fn collect_markers(state: &State) -> Result<Vec<Marker>, Error> {
    collect_marker_chunks(
        state.buffer,
        state.revision,
        CHUNK_LINES,
        editor_read::get_lines,
    )
}

fn collect_marker_chunks(
    buffer: u64,
    revision: u64,
    chunk_lines: u32,
    mut fetch: impl FnMut(u32, u32) -> Result<LineRange, Error>,
) -> Result<Vec<Marker>, Error> {
    let mut markers = Vec::new();
    let mut start_line = 0;
    loop {
        let range = fetch(start_line, chunk_lines)?;
        // Mixing lines from another snapshot would produce markers for the wrong revision.
        if range.buffer != buffer || range.revision != revision {
            return Err(stale_revision());
        }
        scan_range(&range, &mut markers);
        let Some(next) = next_chunk_start(&range, chunk_lines) else {
            break;
        };
        start_line = next;
    }
    markers::sort_markers(&mut markers);
    Ok(markers)
}

fn scan_range(range: &LineRange, markers: &mut Vec<Marker>) {
    for (offset, text) in range.lines.iter().enumerate() {
        let Ok(offset) = u32::try_from(offset) else {
            break;
        };
        let Some(line) = range.start_line.checked_add(offset) else {
            break;
        };
        markers::scan_line(line, text, markers);
    }
}

fn next_chunk_start(range: &LineRange, chunk_lines: u32) -> Option<u32> {
    if range.lines.len() < usize::try_from(chunk_lines).ok()? {
        return None;
    }
    range.start_line.checked_add(chunk_lines)
}

fn stale_revision() -> Error {
    plugin_error(STALE_REVISION, "stale revision")
}

fn publish(state: &State, markers: &[Marker], counts: &Counts) -> Result<(), Error> {
    let decorations = visual::decorations(markers, counts, setting_bool(SHOW_VIRTUAL_TEXT, true));
    editor_decorations::set(state.buffer, state.revision, &decorations)?;
    let signs = visual::signs(markers, setting_bool(SHOW_SIGNS, true));
    editor_signs::set(state.buffer, state.revision, &signs)?;
    let statusline = visual::statusline(counts);
    ui_statusline::set(&statusline)?;
    Ok(())
}

fn setting_bool(key: &str, default: bool) -> bool {
    match config_read::get(key) {
        Ok(Some(SettingValue::Boolean(value))) => value,
        Ok(_) => default,
        Err(error) => {
            eprintln!("markers: cannot read setting {key}: {}", error.message);
            default
        }
    }
}

fn plugin_error(code: i32, message: &str) -> Error {
    Error {
        code,
        message: message.to_string(),
        capability: None,
    }
}

impl CallbackGuest for Plugin {
    async fn on_callback(_callback: Callback) -> Result<(), Error> {
        Ok(())
    }
}

kawi_plugin_sdk::export!(Plugin);

#[cfg(test)]
mod tests;
