// Generated from the card store by `just card header`: notes go below the end marker.
//! Supplementation Node {2}{W}
//! Artifact Creature — Borg, 2/2
//!
//! Artifact creatures you control have "Whenever this creature deals combat damage to a player, put
//! a +1/+1 counter on it."
// End of the generated card header.
// Provisional (unread 9cf7a35353af, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SupplementationNode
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
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
