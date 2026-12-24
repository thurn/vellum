// Generated from the card store by `just card header`: notes go below the end marker.
//! Megatherium {2}{G}
//! Creature — Beast, 4/4
//!
//! Trample
//! When this creature enters, sacrifice it unless you pay {1} for each card in your hand.
// End of the generated card header.
// Provisional (unread b5a235de7bb7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Megatherium
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&unless(
        &sacrifice(this()),
        you(),
        Cost::part(&CostPart::GenericFor(&Amount::Count(&cards_in(
            Zone::Hand,
            &Players::You,
            Filter::Any,
        )))),
    ))])
    .card();
