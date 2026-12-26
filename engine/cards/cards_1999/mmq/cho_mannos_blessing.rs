// Generated from the card store by `just card header`: notes go below the end marker.
//! Cho-Manno's Blessing {W}{W}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! As this Aura enters, choose a color.
//! Enchanted creature has protection from the chosen color. This effect doesn't remove this Aura.
// End of the generated card header.
// Provisional (unread e2f4c644098f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChoMannosBlessing
    .keywords(Keywords::FLASH)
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
