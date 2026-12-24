// Generated from the card store by `just card header`: notes go below the end marker.
//! Beseech the Queen {2/B}{2/B}{2/B}
//! Sorcery
//!
//! ({2/B} can be paid with any two mana or with {B}. This card's mana value is 6.)
//! Search your library for a card with mana value less than or equal to the number of lands you
//! control, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 0deaa688623b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeseechTheQueen
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::stat(
            Stat::ManaValue,
            Comparison::AtMost,
            StatValue::Amount(&Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])))),
        ),
        Found::RevealToHand,
    ))])
    .card();
