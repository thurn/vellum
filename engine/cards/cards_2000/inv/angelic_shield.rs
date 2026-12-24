// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Shield {W}{U}
//! Enchantment
//!
//! Creatures you control get +0/+1.
//! Sacrifice this enchantment: Return target creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 629576ec3b2e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelicShield
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(0, 1)],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&return_to_hand(target())),
    ])
    .card();
