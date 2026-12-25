// Generated from the card store by `just card header`: notes go below the end marker.
//! Coral Barrier {2}{U}
//! Creature — Wall, 1/3
//!
//! Defender (This creature can't attack.)
//! When this creature enters, create a 1/1 blue Squid creature token with islandwalk. (It can't be
//! blocked as long as defending player controls an Island.)
// End of the generated card header.
// Provisional (unread b525fb92f6e9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Coral Barrier
static SQUID: CardDef = Token::SquidToken.keywords(Keywords::ISLANDWALK).card();

pub static CARD: CardDef = Printed::CoralBarrier
    .keywords(Keywords::DEFENDER)
    .abilities(&[when_enters(&create_tokens(you(), &SQUID, 1))])
    .card()
    .creating(&[&SQUID]);
