// Generated from the card store by `just card header`: notes go below the end marker.
//! S.H.I.E.L.D. Deployment Drone {2}{U}
//! Artifact Creature — Robot, 2/2
//!
//! Flying
//! When this creature enters, create a 1/1 white Soldier creature token.
// End of the generated card header.
// Phase draft 783ed74d8674: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: S.H.I.E.L.D. Deployment Drone
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::SHIELDDeploymentDrone
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&create_tokens(you(), &SOLDIER, 1))])
    .card()
    .creating(&[&SOLDIER]);
