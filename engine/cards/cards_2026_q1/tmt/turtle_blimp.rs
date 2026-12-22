// Generated from the card store by `just card header`: notes go below the end marker.
//! Turtle Blimp {5}
//! Artifact — Vehicle, 3/4
//!
//! Flying
//! When this Vehicle enters, create a 2/2 red Mutant creature token.
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Phase draft 859e2f3d29b4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Turtle Blimp
static MUTANT: CardDef = Token::MutantToken.card();

pub static CARD: CardDef = Printed::TurtleBlimp
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&create_tokens(you(), &MUTANT, 1)),
        Ability::crew(2),
    ])
    .card()
    .creating(&[&MUTANT]);
