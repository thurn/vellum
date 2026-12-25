// Generated from the card store by `just card header`: notes go below the end marker.
//! Radiant Grace {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+0 and has vigilance.
//! When enchanted creature dies, return this card to the battlefield transformed under your control
//! attached to target opponent.
//!
//! Radiant Restraints
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Creatures enchanted player controls enter tapped.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::RadiantGrace,
    PrintedShape::RadiantGrace,
    &[
        Printed::RadiantGrace.abilities(&[
            Ability::spell().target(&TargetSpec::creature()),
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::VIGILANCE),
                ],
            }),
            Ability::triggered(
                &const {
                    Trigger::of(
                        vellum_card::TriggerEvent::Dies,
                        vellum_card::Subject::AttachedTo,
                    )
                },
            )
            .target(&TargetSpec::opponent())
            .effect(&return_transformed_attached(
                this_card_in_graveyard(),
                you(),
                Recipients::Players(target_player()),
            )),
        ]),
        Printed::RadiantRestraints.abilities(&[
            Ability::spell().target(&TargetSpec::player()),
            Ability::replacing(&Replacement::enter_tapped(&Filter::All(&[
                creature(),
                Filter::Whose(&Players::Enchanted),
            ]))),
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
