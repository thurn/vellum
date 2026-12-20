// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Shield {W}{U}
//! Enchantment
//!
//! Creatures you control get +0/+1.
//! Sacrifice this enchantment: Return target creature to its owner's hand.
// End of the generated card header.
// Phase draft 629576ec3b2e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
