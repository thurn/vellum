// Generated from the card store by `just card header`: notes go below the end marker.
//! Reef Worm {3}{U}
//! Creature — Worm, 0/1
//!
//! When this creature dies, create a 3/3 blue Fish creature token with "When this token dies,
//! create a 6/6 blue Whale creature token with 'When this token dies, create a 9/9 blue Kraken
//! creature token.'"
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static KRAKEN: CardDef = Token::KrakenToken.card();
static WHALE: CardDef = Token::WhaleToken
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &KRAKEN, 1))])
    .card()
    .creating(&[&KRAKEN]);
static FISH: CardDef = Token::FishToken
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &WHALE, 1))])
    .card()
    .creating(&[&WHALE]);

pub static CARD: CardDef = Printed::ReefWorm
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &FISH, 1))])
    .card()
    .creating(&[&FISH]);
