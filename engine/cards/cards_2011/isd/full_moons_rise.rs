// Generated from the card store by `just card header`: notes go below the end marker.
//! Full Moon's Rise {1}{G}
//! Enchantment
//!
//! Werewolf creatures you control get +1/+0 and have trample.
//! Sacrifice this enchantment: Regenerate all Werewolf creatures you control.
// End of the generated card header.
// Provisional (unread 44bd55b874fa, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FullMoonsRise
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Werewolf),
            ])),
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&regenerate(permanents(
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Werewolf),
                Filter::Whose(&Players::You),
            ]),
        ))),
    ])
    .card();
