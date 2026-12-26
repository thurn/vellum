// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirari's Wake {3}{G}{W}
//! Enchantment
//!
//! Creatures you control get +1/+1.
//! Whenever you tap a land for mana, add one mana of any type that land produced.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirarisWake
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::mana_change(&ManaChange::adds(
            Tapped::Your(Filter::Types(Types::LAND)),
            Added::TypeProduced,
        )),
    ])
    .card();
