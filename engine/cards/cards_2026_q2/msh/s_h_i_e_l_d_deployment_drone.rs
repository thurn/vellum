// Generated from the card store by `just card header`: notes go below the end marker.
//! S.H.I.E.L.D. Deployment Drone {2}{U}
//! Artifact Creature — Robot, 2/2
//!
//! Flying
//! When this creature enters, create a 1/1 white Soldier creature token.
// End of the generated card header.
// Provisional (unread 783ed74d8674, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: S.H.I.E.L.D. Deployment Drone
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::SHIELDDeploymentDrone
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&create_tokens(you(), &SOLDIER, 1))])
    .card()
    .creating(&[&SOLDIER]);
