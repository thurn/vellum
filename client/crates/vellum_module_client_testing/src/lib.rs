//! In-memory fixtures for testing table contributions and their wording.

use vellum_module_client::{ClientRegistration, Msg, PlayerState, PlayerView};
use vellum_words::Words;

/// An idle view whose life totals start with the viewer and follow turn order.
/// Returns `None` unless the view has two to six seats.
#[must_use]
pub fn player_view(life_totals: &[i64]) -> Option<PlayerView> {
    let [you, next, others @ ..] = life_totals else {
        return None;
    };
    if others.len() > 4 {
        return None;
    }
    let mut view = PlayerView::neutral(PlayerState::neutral(*you), PlayerState::neutral(*next));
    view.players
        .seats
        .extend(others.iter().copied().map(PlayerState::neutral));
    Some(view)
}

/// Format a typed message with the client's English words.
#[must_use]
pub fn english(message: &Msg) -> String {
    Words::english().format(message)
}

/// Format a typed message with the English words of the supplied registration.
#[must_use]
pub fn english_with(registration: &ClientRegistration, message: &Msg) -> String {
    Words::english()
        .with_modules(registration.words.as_slice())
        .format(message)
}
