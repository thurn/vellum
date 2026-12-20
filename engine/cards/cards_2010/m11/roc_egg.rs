// Generated from the card store by `just card header`: notes go below the end marker.
//! Roc Egg {2}{W}
//! Creature — Bird Egg, 0/3
//!
//! Defender (This creature can't attack.)
//! When this creature dies, create a 3/3 white Bird creature token with flying.
// End of the generated card header.
// Phase draft 33b2a7324e8f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Roc Egg
static BIRD: CardDef = Token::BirdToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::RocEgg
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &BIRD, 1))])
    .card()
    .creating(&[&BIRD]);
