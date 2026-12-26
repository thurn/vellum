// Generated from the card store by `just card header`: notes go below the end marker.
//! Howl of the Hunt {2}{G}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! When this Aura enters, if enchanted creature is a Wolf or Werewolf, untap that creature.
//! Enchanted creature gets +2/+2 and has vigilance.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const HUNTER: Condition = Condition::Is(
    Objects::AttachedTo,
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Wolf),
        Filter::Subtype(Subtype::Werewolf),
    ]),
);
pub static CARD: CardDef = Printed::HowlOfTheHunt
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&HUNTER)
            .effect(&Effect::Untap(Objects::AttachedTo)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
