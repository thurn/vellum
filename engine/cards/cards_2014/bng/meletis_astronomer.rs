// Generated from the card store by `just card header`: notes go below the end marker.
//! Meletis Astronomer {1}{U}
//! Creature — Human Wizard, 1/3
//!
//! Heroic — Whenever you cast a spell that targets this creature, look at the top three cards of
//! your library. You may reveal an enchantment card from among them and put it into your hand. Put
//! the rest on the bottom of your library in any order.
// End of the generated card header.
// Provisional (unread 41a765f793a4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MeletisAstronomer
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&dig(
                you(),
                3,
                Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::ENCHANTMENT))),
                LibraryOrder::Any,
            )),
    ])
    .card();
