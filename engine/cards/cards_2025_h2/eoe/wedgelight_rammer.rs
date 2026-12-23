// Generated from the card store by `just card header`: notes go below the end marker.
//! Wedgelight Rammer {3}{W}
//! Artifact — Spacecraft, 3/4
//!
//! When this Spacecraft enters, create a 2/2 colorless Robot artifact creature token.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 9+.)
//! 9+ | Flying, first strike
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Wedgelight Rammer
static ROBOT: CardDef = Token::RobotTokenC22.card();

pub static CARD: CardDef = Printed::WedgelightRammer
    .abilities(&[
        when_enters(&create_tokens(you(), &ROBOT, 1)),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<9>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(4)),
            Modification::AddKeywords(Keywords::FLYING.union(Keywords::FIRST_STRIKE)),
        ])),
    ])
    .card()
    .creating(&[&ROBOT]);
