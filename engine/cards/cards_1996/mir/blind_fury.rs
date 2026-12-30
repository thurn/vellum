// Generated from the card store by `just card header`: notes go below the end marker.
//! Blind Fury {2}{R}{R}
//! Instant
//!
//! All creatures lose trample until end of turn. If a creature would deal combat damage to a
//! creature this turn, it deals double that damage to that creature instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlindFury
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(creature()),
            &[Modification::LoseKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        ),
        multiply_combat_damage_between_creatures(2),
    ]))])
    .card();
