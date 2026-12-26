// Generated from the card store by `just card header`: notes go below the end marker.
//! Kess, Dissident Mage {1}{U}{B}{R}
//! Legendary Creature — Human Wizard, 3/4
//!
//! Flying
//! Once during each of your turns, you may cast an instant or sorcery spell from your graveyard. If
//! a spell cast this way would be put into your graveyard, exile it instead.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Once during each of your turns, you may cast an instant or sorcery spell from your graveyard. If a
/// spell cast this way would be put into your graveyard, exile it instead."
static ONE_EACH_TURN: EachTurnCast = EachTurnCast {
    spells: instant_or_sorcery(),
    parts: &[],
    exiled_instead: true,
};

pub static CARD: CardDef = Printed::KessDissidentMage
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::cast_from_graveyard_each_turn_paying(
        &ONE_EACH_TURN,
    )])
    .card();
