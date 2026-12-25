// Generated from the card store by `just card header`: notes go below the end marker.
//! Pontiff of Blight {4}{B}{B}
//! Creature — Zombie Cleric, 2/7
//!
//! Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and
//! you gain that much life.)
//! Other creatures you control have extort. (If a creature has multiple instances of extort, each
//! triggers separately.)
// End of the generated card header.
// Provisional (unread 404a64bcd20f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PontiffOfBlight
    .abilities(&[
        Ability::EXTORT,
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::EXTORT])
    .card();
