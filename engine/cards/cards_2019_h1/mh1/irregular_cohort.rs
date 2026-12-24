// Generated from the card store by `just card header`: notes go below the end marker.
//! Irregular Cohort {2}{W}{W}
//! Creature — Shapeshifter, 2/2
//!
//! Changeling (This card is every creature type.)
//! When this creature enters, create a 2/2 colorless Shapeshifter creature token with changeling.
// End of the generated card header.
// Phase draft c29501b3c5f9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Irregular Cohort
static SHAPESHIFTER: CardDef = Token::ShapeshifterToken
    .keywords(Keywords::CHANGELING)
    .card();

pub static CARD: CardDef = Printed::IrregularCohort
    .keywords(Keywords::CHANGELING)
    .abilities(&[when_enters(&create_tokens(you(), &SHAPESHIFTER, 1))])
    .card()
    .creating(&[&SHAPESHIFTER]);
