// Generated from the card store by `just card header`: notes go below the end marker.
//! Fires of Yavimaya {1}{R}{G}
//! Enchantment
//!
//! Creatures you control have haste.
//! Sacrifice this enchantment: Target creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 5d5a68f25600, rulings, ui): `just set debt` says what is left to settle.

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
