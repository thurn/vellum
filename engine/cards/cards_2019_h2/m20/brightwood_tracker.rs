// Generated from the card store by `just card header`: notes go below the end marker.
//! Brightwood Tracker {3}{G}
//! Creature — Elf Scout, 2/4
//!
//! {5}{G}, {T}: Look at the top four cards of your library. You may reveal a creature card from
//! among them and put it into your hand. Put the rest on the bottom of your library in a random
//! order.
// End of the generated card header.
// Provisional (unread 458512b7692c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrightwoodTracker
    .abilities(&[
        Ability::activated(Cost::of(mana("{5}{G}"), &[CostPart::TAP])).effect(&dig(
            you(),
            4,
            Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::CREATURE))),
            LibraryOrder::Random,
        )),
    ])
    .card();
