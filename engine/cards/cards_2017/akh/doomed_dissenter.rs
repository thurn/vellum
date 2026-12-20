// Generated from the card store by `just card header`: notes go below the end marker.
//! Doomed Dissenter {1}{B}
//! Creature — Human, 1/1
//!
//! When this creature dies, create a 2/2 black Zombie creature token.
// End of the generated card header.
// Phase draft ea5f31f72310: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Doomed Dissenter
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::DoomedDissenter
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &ZOMBIE, 1))])
    .card()
    .creating(&[&ZOMBIE]);
