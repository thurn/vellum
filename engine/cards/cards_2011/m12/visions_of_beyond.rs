// Generated from the card store by `just card header`: notes go below the end marker.
//! Visions of Beyond {U}
//! Instant
//!
//! Draw a card. If a graveyard has twenty or more cards in it, draw three cards instead.
// End of the generated card header.
// Provisional (unread 14ed7b0daedb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VisionsOfBeyond
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Compare(
            Amount::Most(
                Players::EachPlayer,
                &Amount::Count(&graveyard_of(&Players::You)),
            ),
            Comparison::AtLeast,
            Amount::Fixed(20),
        ),
        &draw(you(), 3),
        &draw(you(), 1),
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
