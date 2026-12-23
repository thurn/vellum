// Generated from the card store by `just card header`: notes go below the end marker.
//! Sporeweb Weaver {2}{G}
//! Creature — Spider, 1/4
//!
//! Reach, hexproof from blue
//! Whenever this creature is dealt damage, you gain 1 life and create a 1/1 green Saproling
//! creature token.
// End of the generated card header.
// Phase draft 4dd25d9fa762: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Sporeweb Weaver
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::SporewebWeaver
    .keywords(Keywords::REACH.union(Keywords::HEXPROOF_FROM_BLUE))
    .abilities(&[
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&sequence(&[
            gain_life(you(), 1),
            create_tokens(you(), &SAPROLING, 1),
        ])),
    ])
    .card()
    .creating(&[&SAPROLING]);
