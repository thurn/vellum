// Generated from the card store by `just card header`: notes go below the end marker.
//! Parhelion II {6}{W}{W}
//! Legendary Artifact — Vehicle, 5/5
//!
//! Flying, first strike, vigilance
//! Whenever Parhelion II attacks, create two 4/4 white Angel creature tokens with flying and
//! vigilance that are attacking.
//! Crew 4 (Tap any number of creatures you control with total power 4 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Parhelion II
static ANGEL: CardDef = Token::AngelToken
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .card();

pub static CARD: CardDef = Printed::ParhelionIi
    .keywords(
        Keywords::FIRST_STRIKE
            .union(Keywords::FLYING)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        whenever_attacks(&create_tokens_arriving(
            you(),
            &ANGEL,
            Amount::Fixed(2),
            Arrival {
                attacking: Arrival::attacking(Players::EachOpponent).attacking,
                ..Arrival::NONE
            },
        )),
        Ability::crew(4),
    ])
    .card()
    .creating(&[&ANGEL]);
