//! The form in which `app_client`'s build script embeds a story in the packaged catalog.

use vellum_protocol::protocol::Side;

use super::{Body, Capture, Story};

/// The text to embed for the story `name`, and whether it plays through several views. An
/// authored table becomes a recording. Any other story is embedded as it is written.
///
/// # Errors
/// Says why the story does not parse or cannot be written as a recording.
pub fn embedded_text(name: &str, text: String) -> Result<(String, bool), String> {
    if !(text.starts_with("story table ") || text.starts_with("story feature ")) {
        return Ok((text, false));
    }
    let story = Story::parse(&text)?;
    let Body::Table(table) = story.body else {
        return Ok((text, false));
    };
    let plays = table.views.len() > 1 && table.actions.is_empty();
    let capture = Capture {
        source: name.to_owned(),
        at: 0,
        seat: Side::YOU,
        scale: 1.0,
        catch_up: false,
        messages: table.messages(),
        story_catalog: None,
        end_press: None,
        actions: table.actions,
    };
    capture
        .write(
            story.header,
            table.feature.as_deref(),
            story.profile.as_deref(),
        )
        .map(|text| (text, plays))
        .map_err(|why| why.to_string())
}
