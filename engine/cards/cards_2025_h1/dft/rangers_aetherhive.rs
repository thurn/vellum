// Generated from the card store by `just card header`: notes go below the end marker.
//! Rangers' Aetherhive {1}{G}{U}
//! Artifact — Vehicle, 3/5
//!
//! Vigilance
//! Whenever you activate an exhaust ability, create a 1/1 colorless Thopter artifact creature token
//! with flying.
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::RangersAetherhive
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::activates_exhaust(Players::You)).effect(&create_tokens(
            you(),
            &THOPTER,
            1,
        )),
        Ability::crew(1),
    ])
    .card()
    .creating(&[&THOPTER]);
