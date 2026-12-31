// Generated from the card store by `just card header`: notes go below the end marker.
//! Ward of Lights {W}{W}
//! Enchantment — Aura
//!
//! You may cast this spell as though it had flash. If you cast it any time a sorcery couldn't have
//! been cast, the controller of the permanent it becomes sacrifices it at the beginning of the next
//! cleanup step.
//! Enchant creature
//! As this Aura enters, choose a color.
//! Enchanted creature has protection from the chosen color. This effect doesn't remove this Aura.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WardOfLights
    .casting(&[CastingOption::FlashUntilCleanup])
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Sparing(
                &Protection::ChosenColor,
                SparedAuras::This,
            ))],
        }),
    ])
    .card();
