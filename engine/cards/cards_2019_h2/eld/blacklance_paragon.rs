// Generated from the card store by `just card header`: notes go below the end marker.
//! Blacklance Paragon {1}{B}
//! Creature — Human Knight, 3/1
//!
//! Flash
//! When this creature enters, target Knight gains deathtouch and lifelink until end of turn.
// End of the generated card header.
// Provisional (unread 96056a34246b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlacklanceParagon
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Knight),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(
                Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
