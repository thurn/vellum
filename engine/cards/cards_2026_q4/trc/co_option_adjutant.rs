// Generated from the card store by `just card header`: notes go below the end marker.
//! Co-Option Adjutant {3}{U}
//! Artifact Creature — Borg, 3/3
//!
//! Artifact creatures you control have "Whenever this creature deals combat damage to a player,
//! draw a card."
// End of the generated card header.
// Provisional (unread 0dfe77f6b652, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoOptionAdjutant
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
    ])
    .card();
