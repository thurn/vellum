// Generated from the card store by `just card header`: notes go below the end marker.
//! U.S.S. Cerritos, Following Up {5}
//! Legendary Artifact — Spacecraft, 4/4
//!
//! When U.S.S. Cerritos enters, create two 1/1 red Officer creature tokens.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 6+.)
//! 6+ | Flying
// End of the generated card header.
// Provisional (unread d9bac5bd8b4a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: U.S.S. Cerritos, Following Up
static OFFICER: CardDef = Token::OfficerToken.card();

pub static CARD: CardDef = Printed::USSCerritosFollowingUp
    .abilities(&[
        when_enters(&create_tokens(you(), &OFFICER, 2)),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<6>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
            Modification::AddKeywords(Keywords::FLYING),
        ])),
    ])
    .card()
    .creating(&[&OFFICER]);
