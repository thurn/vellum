// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarkhan's Dragonfire {3}{R}{R}
//! Sorcery
//!
//! Sarkhan's Dragonfire deals 3 damage to any target.
//! Look at the top five cards of your library. You may reveal a red card from among them and put it
//! into your hand. Put the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (unread 4242aea11f12, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SarkhansDragonfire
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(3),
            dig(
                you(),
                5,
                Taken::Choose(&may_reveal_into_hand(Filter::Colors(Colors::RED))),
                LibraryOrder::Random,
            ),
        ]))])
    .card();
