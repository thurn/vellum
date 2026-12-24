// Generated from the card store by `just card header`: notes go below the end marker.
//! Featherbrained Filcher {W}
//! Creature — Bird Mutant, 0/2
//!
//! Flying
//! When this creature leaves the battlefield, create a Food token. (It's an artifact with "{2},
//! {T}, Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Provisional (unread b8e9cf43b131, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::FeatherbrainedFilcher
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::LEAVES).effect(&create_tokens(you(), &FOOD, 1))])
    .card()
    .creating(&[&FOOD]);
