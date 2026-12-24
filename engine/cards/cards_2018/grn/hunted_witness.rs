// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunted Witness {W}
//! Creature — Human, 1/1
//!
//! When this creature dies, create a 1/1 white Soldier creature token with lifelink.
// End of the generated card header.
// Provisional (unread a0056833b52a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Hunted Witness
static SOLDIER: CardDef = Token::SoldierToken.keywords(Keywords::LIFELINK).card();

pub static CARD: CardDef = Printed::HuntedWitness
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &SOLDIER, 1))])
    .card()
    .creating(&[&SOLDIER]);
