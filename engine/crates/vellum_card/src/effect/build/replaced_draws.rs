//! A replacement of each draw of a player for a time.

use crate::continuous::Duration;
use crate::effect::{Effect, Players};

/// [`Effect::ReplaceNextDraw`] of each draw, not only the next: "until end of turn, if [player]
/// would draw a card, instead [effect]" ([CR 614.11]): "Some effects replace card draws." Within
/// `instead`, [`super::that_player`] is the player whose draw it replaces. A draw that `instead`
/// makes is not replaced by the same effect again (see CR 614.5), and it replaces a draw from an
/// empty library too. Plagiarize.
///
/// [CR 614.11]: https://yawgatog.com/resources/magic-rules/#R61411
pub const fn replace_draws_until(
    player: Players,
    instead: &'static Effect,
    duration: Duration,
) -> Effect {
    Effect::ReplaceNextDraw {
        player,
        instead,
        lasting: Some(duration),
    }
}
