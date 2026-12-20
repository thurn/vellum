// Generated from the card store by `just card header`: notes go below the end marker.
//! Fires of Yavimaya {1}{R}{G}
//! Enchantment
//!
//! Creatures you control have haste.
//! Sacrifice this enchantment: Target creature gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft 5d5a68f25600: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiresOfYavimaya
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
