// Generated from the card store by `just card header`: notes go below the end marker.
//! Grisly Transformation {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, draw a card.
//! Enchanted creature has intimidate. (It can't be blocked except by artifact creatures and/or
//! creatures that share a color with it.)
// End of the generated card header.
// Provisional (unread 114a2bad90ac, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrislyTransformation
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&draw(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::INTIMIDATE)],
        }),
    ])
    .card();
