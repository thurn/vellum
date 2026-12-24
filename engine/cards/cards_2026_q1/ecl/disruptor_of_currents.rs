// Generated from the card store by `just card header`: notes go below the end marker.
//! Disruptor of Currents {3}{U}{U}
//! Creature — Merfolk Wizard, 3/3
//!
//! Flash
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! When this creature enters, return up to one other target nonland permanent to its owner's hand.
// End of the generated card header.
// Provisional (unread 1a52b33628bc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DisruptorOfCurrents
    .keywords(Keywords::CONVOKE.union(Keywords::FLASH))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            )
            .other(),
        )
        .effect(&return_to_hand(target()))])
    .card();
