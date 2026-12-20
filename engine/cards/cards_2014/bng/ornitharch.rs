// Generated from the card store by `just card header`: notes go below the end marker.
//! Ornitharch {3}{W}{W}
//! Creature — Archon, 3/3
//!
//! Flying
//! Tribute 2 (As this creature enters, an opponent of your choice may put two +1/+1 counters on
//! it.)
//! When this creature enters, if tribute wasn't paid, create two 1/1 white Bird creature tokens
//! with flying.
// End of the generated card header.
// Phase draft 8c721c41c332: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Ornitharch
static BIRD: CardDef = Token::BirdTokenW11.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::Ornitharch
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::tribute(2),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::TributeNotPaid)
            .effect(&create_tokens(you(), &BIRD, 2)),
    ])
    .card()
    .creating(&[&BIRD]);
