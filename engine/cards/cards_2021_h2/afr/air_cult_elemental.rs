// Generated from the card store by `just card header`: notes go below the end marker.
//! Air-Cult Elemental {4}{U}{U}
//! Creature — Elemental, 2/5
//!
//! Flying
//! Whirlwind — When this creature enters, return up to one other target creature to its owner's
//! hand.
// End of the generated card header.
// Provisional (unread 72734c5fdd89, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AirCultElemental
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other(),
        )
        .effect(&return_to_hand(target()))])
    .flavor_words(&[FlavorWord::new(0, "Whirlwind")])
    .card();
