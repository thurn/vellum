// Generated from the card store by `just card header`: notes go below the end marker.
//! Fungus Sliver {3}{G}
//! Creature — Fungus Sliver, 2/2
//!
//! All Sliver creatures have "Whenever this creature is dealt damage, put a +1/+1 counter on it."
//! (It must survive the damage to get the counter.)
// End of the generated card header.
// Provisional (unread 3618db1ce84e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FungusSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
