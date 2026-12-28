// Generated from the card store by `just card header`: notes go below the end marker.
//! Happy Hogan, Bodyguard {5}{U}
//! Legendary Creature — Human Advisor, 3/3
//!
//! Vigilance
//! When Happy Hogan enters, the owner of target creature an opponent controls puts it into their
//! library second from the top or on the bottom.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HappyHoganBodyguard
    .keywords(Keywords::VIGILANCE)
    .abilities(&[when_enters(&put_into_library(
        target(),
        LibraryPosition::FromTopOrBottom(2),
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ]),
    ))])
    .card();
