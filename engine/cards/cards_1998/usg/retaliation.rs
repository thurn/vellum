// Generated from the card store by `just card header`: notes go below the end marker.
//! Retaliation {2}{G}
//! Enchantment
//!
//! Creatures you control have "Whenever this creature becomes blocked by a creature, this creature
//! gets +1/+1 until end of turn."
// End of the generated card header.
// Provisional (unread 89f84cb91a7e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Retaliation
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::triggered(
        &const { Trigger::becomes_blocked_by(&Filter::Types(Types::CREATURE)) },
    )
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
