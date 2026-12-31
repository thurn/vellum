//! The start menu's destination for an installed mode.

use app_screens::screens::start::{DeckEntry, FormatPick};
use vellum_module::{DeckRole, Mode};

/// Describe `mode` to the start menu, or `None` for a mode that offers no deck. The deck list
/// lives as long as the app, so ask once for each mode.
#[must_use]
pub fn mode_pick(mode: &Mode) -> Option<FormatPick> {
    let decks: Vec<_> = (mode.decks.iter())
        .map(|deck| DeckEntry {
            key: deck.key,
            title: deck.title,
        })
        .collect();
    let seats = mode.format.seats();
    FormatPick::new(
        mode.id.as_str(),
        mode.title,
        decks.leak(),
        seats.min..=seats.max,
        mode.format.decks().contains(&DeckRole::SharedLibrary),
    )
}
