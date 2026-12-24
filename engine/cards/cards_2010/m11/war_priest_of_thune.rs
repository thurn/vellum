// Generated from the card store by `just card header`: notes go below the end marker.
//! War Priest of Thune {1}{W}
//! Creature — Human Cleric, 2/2
//!
//! When this creature enters, you may destroy target enchantment.
// End of the generated card header.
// Provisional (unread a772d89e40a2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarPriestOfThune
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&may(you(), &destroy(target())))])
    .card();
