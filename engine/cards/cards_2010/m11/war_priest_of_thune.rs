// Generated from the card store by `just card header`: notes go below the end marker.
//! War Priest of Thune {1}{W}
//! Creature — Human Cleric, 2/2
//!
//! When this creature enters, you may destroy target enchantment.
// End of the generated card header.
// Phase draft a772d89e40a2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarPriestOfThune
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&may(you(), &destroy(target())))])
    .card();
