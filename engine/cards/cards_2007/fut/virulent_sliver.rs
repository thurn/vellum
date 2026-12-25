// Generated from the card store by `just card header`: notes go below the end marker.
//! Virulent Sliver {G}
//! Creature — Sliver, 1/1
//!
//! All Sliver creatures have poisonous 1. (Whenever a Sliver deals combat damage to a player, that
//! player gets a poison counter. A player with ten or more poison counters loses the game.)
// End of the generated card header.
// Provisional (unread 658add2f9200, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VirulentSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::poisonous(1)])
    .card();
