// Generated from the card store by `just card header`: notes go below the end marker.
//! Fortifying Provisions {2}{W}
//! Enchantment
//!
//! Creatures you control get +0/+1.
//! When this enchantment enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice
//! this token: You gain 3 life.")
// End of the generated card header.
// Provisional (unread 5af9a6df0300, rulings, ui): `just set debt` says what is left to settle.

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
