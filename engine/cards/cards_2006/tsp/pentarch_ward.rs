// Generated from the card store by `just card header`: notes go below the end marker.
//! Pentarch Ward {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! As this Aura enters, choose a color.
//! When this Aura enters, draw a card.
//! Enchanted creature has protection from the chosen color. This effect doesn't remove this Aura.
// End of the generated card header.
// Provisional (unread c99f1a25ce59, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PentarchWard
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        when_enters(&draw(you(), 1)),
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
