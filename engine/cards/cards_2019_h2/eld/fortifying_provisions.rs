// Generated from the card store by `just card header`: notes go below the end marker.
//! Fortifying Provisions {2}{W}
//! Enchantment
//!
//! Creatures you control get +0/+1.
//! When this enchantment enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice
//! this token: You gain 3 life.")
// End of the generated card header.
// Phase draft 5af9a6df0300: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::FortifyingProvisions
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(0, 1)],
        }),
        when_enters(&create_tokens(you(), &FOOD, 1)),
    ])
    .card()
    .creating(&[&FOOD]);
