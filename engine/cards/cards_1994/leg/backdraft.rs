// Generated from the card store by `just card header`: notes go below the end marker.
//! Backdraft {1}{R}
//! Instant
//!
//! Choose a player who cast one or more sorcery spells this turn. Backdraft deals damage to that
//! player equal to half the damage dealt by one of those sorcery spells this turn, rounded down.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Backdraft
    .abilities(&[
        Ability::spell().effect(&deal_half_of_spells_damage(&Filter::Types(Types::SORCERY)))
    ])
    .card();
