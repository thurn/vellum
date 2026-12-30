//! Whom a rule change may keep from playing lands.
//!
//! Implements: none. Classifies rule changes described by card definitions (see CR 305.2b).

use vellum_card::Players;

/// Whether `players` is allowed on a `Governed::PlayLands` rule with `When::Never`: those every
/// rule for players allows (`supported_players`), the player a resolving effect targets, "Target
/// player can't play lands this turn", and "each opponent who controls more lands than you", who
/// are found with the layers.
pub(super) const fn play_lands_players_allowed(players: Players, supported_players: bool) -> bool {
    supported_players
        || matches!(
            players,
            Players::Target(_)
                | Players::OpponentsControllingMore(_)
                | Players::ControllingMostPermanents
        )
}
