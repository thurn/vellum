// Generated from the card store by `just card header`: notes go below the end marker.
//! Plated Pegasus {2}{W}
//! Creature — Pegasus, 1/2
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Flying
//! If a spell would deal damage to a permanent or player, prevent 1 damage that spell would deal to
//! that permanent or player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Damage a spell would deal, to a permanent or player.
static FROM_SPELLS: DamageMatch = DamageMatch {
    source: Filter::InZone(Zone::Stack),
    to: None,
    combat: None,
};

pub static CARD: CardDef = Printed::PlatedPegasus
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::replacing(&Replacement::prevents_some_damage(
        &FROM_SPELLS,
        1,
    ))])
    .card();
