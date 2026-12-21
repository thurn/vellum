// Generated from the card store by `just card header`: notes go below the end marker.
//! Broadcast Rambler {4}{W}
//! Artifact — Vehicle, 5/4
//!
//! When this Vehicle enters, create a 1/1 colorless Thopter artifact creature token with flying.
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Phase draft 142f7ed079c3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Broadcast Rambler
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::BroadcastRambler
    .abilities(&[
        when_enters(&create_tokens(you(), &THOPTER, 1)),
        Ability::crew(1),
    ])
    .card()
    .creating(&[&THOPTER]);
