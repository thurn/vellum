// Generated from the card store by `just card header`: notes go below the end marker.
//! Feline Sovereign {2}{G}
//! Creature — Cat, 2/3
//!
//! Other Cats you control get +1/+1 and have protection from Dogs.
//! Whenever one or more Cats you control deal combat damage to a player, destroy up to one target
//! artifact or enchantment that player controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CATS_DEAL_DAMAGE: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[Filter::Subtype(Subtype::Cat), Filter::Whose(&Players::You)]),
    Players::EachPlayer,
);

pub static CARD: CardDef = Printed::FelineSovereign
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Cat),
            ]))),
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddProtection(Protection::From(&Filter::Subtype(Subtype::Dog))),
            ],
        }),
        Ability::triggered(&CATS_DEAL_DAMAGE)
            .target(
                &TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::ENCHANTMENT),
                    ]),
                )
                .that_player_controls(),
            )
            .effect(&destroy(target())),
    ])
    .card();
