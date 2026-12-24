// Generated from the card store by `just card header`: notes go below the end marker.
//! Dunes of the Dead
//! Land — Desert
//!
//! {T}: Add {C}.
//! When this land is put into a graveyard from the battlefield, create a 2/2 black Zombie creature
//! token.
// End of the generated card header.
// Provisional (unread 30271680ca3b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Dunes of the Dead
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::DunesOfTheDead
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &ZOMBIE, 1)),
    ])
    .card()
    .creating(&[&ZOMBIE]);
