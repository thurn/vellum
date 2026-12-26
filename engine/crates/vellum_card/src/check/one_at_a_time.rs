//! Several players who discard or sacrifice "of their choice" all choose before anything moves (see
//! CR 101.4), which an instruction done for one player after another can't do.

use super::{Checked, Malformed};
use crate::effect::{Amount, Effect, Players};

/// Refuses a "for each player" whose whole instruction is a discard or sacrifice of that player's
/// choice, where the instruction could name the players itself ([`Malformed::OneAtATime`]). A
/// discard can, unless its count is each player's own and the players are no group
/// ([`Players::is_each`]).
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "no other instruction asks several players to choose what they discard or sacrifice"
)]
pub(super) const fn players(effect: &Effect) -> Checked {
    let Effect::ForEachPlayer {
        players, effect, ..
    } = effect
    else {
        return Ok(());
    };
    let at_once = match effect {
        Effect::Discard {
            player: Players::ThatPlayer,
            count,
        } => players.is_each() || matches!(count, Amount::Fixed(_)),
        Effect::SacrificeChosen {
            player: Players::ThatPlayer,
            ..
        } => true,
        _ => false,
    };
    if at_once {
        Err(Malformed::OneAtATime)
    } else {
        Ok(())
    }
}
