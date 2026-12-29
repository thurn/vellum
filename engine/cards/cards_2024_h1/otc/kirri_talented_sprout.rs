// Generated from the card store by `just card header`: notes go below the end marker.
//! Kirri, Talented Sprout {1}{R}{G}{W}
//! Legendary Creature — Plant Druid, 0/3
//!
//! Other Plants and Treefolk you control get +2/+0.
//! At the beginning of each of your postcombat main phases, return target Plant, Treefolk, or land
//! card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KirriTalentedSprout
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Plant),
                    Filter::Subtype(Subtype::Treefolk),
                ]),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::PostcombatMain, Players::You))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Subtype(Subtype::Plant),
                        Filter::Whose(&Players::You),
                    ]),
                    Filter::All(&[
                        Filter::Subtype(Subtype::Treefolk),
                        Filter::Whose(&Players::You),
                    ]),
                    Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
