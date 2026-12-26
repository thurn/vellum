// Generated from the card store by `just card header`: notes go below the end marker.
//! General Ferrous Rokiric {1}{R}{W}
//! Legendary Creature — Human Soldier, 3/1
//!
//! Hexproof from monocolored
//! Whenever you cast a multicolored spell, create a 4/4 red and white Golem artifact creature
//! token.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: General Ferrous Rokiric
static GOLEM: CardDef = Token::GolemTokenWr.card();

pub static CARD: CardDef = Printed::GeneralFerrousRokiric
    .keywords(Keywords::HEXPROOF_FROM_MONOCOLORED)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Multicolored))
            .effect(&create_tokens(you(), &GOLEM, 1)),
    ])
    .card()
    .creating(&[&GOLEM]);
