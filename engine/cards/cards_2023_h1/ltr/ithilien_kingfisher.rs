// Generated from the card store by `just card header`: notes go below the end marker.
//! Ithilien Kingfisher {2}{U}
//! Creature — Bird, 2/1
//!
//! Flying
//! When this creature dies, draw a card.
// End of the generated card header.
// Provisional (unread 2e8e5f8a822f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IthilienKingfisher
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))])
    .card();
