// Generated from the card store by `just card header`: notes go below the end marker.
//! Pheres-Band Brawler {4}{G}{G}
//! Creature — Centaur Warrior, 4/4
//!
//! When this creature enters, it fights up to one target creature you don't control. (Each deals
//! damage equal to its power to the other.)
// End of the generated card header.
// Provisional (unread 933c223abc27, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PheresBandBrawler
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Whose(&Players::You)),
            ]),
        ))
        .effect(&fight(this(), target()))])
    .card();
