// Generated from the card store by `just card header`: notes go below the end marker.
//! Benevolent Blessing {1}{W}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! As this Aura enters, choose a color.
//! Enchanted creature has protection from the chosen color. This effect doesn't remove Auras and
//! Equipment you control that are already attached to it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BenevolentBlessing
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Sparing(
                &Protection::ChosenColor,
                SparedAuras::Yours,
            ))],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
