// Generated from the card store by `just card header`: notes go below the end marker.
//! Ranger of Eos {3}{W}
//! Creature — Human Soldier Ranger, 3/2
//!
//! When this creature enters, you may search your library for up to two creature cards with mana
//! value 1 or less, reveal them, put them into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 271a1ff0d86c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RangerOfEos
    .abilities(&[when_enters(&may(
        you(),
        &Effect::Search {
            player: Players::You,
            filter: Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most(1)]),
            count: Amount::Fixed(2),
            found: Found::RevealToHand,
        },
    ))])
    .card();
