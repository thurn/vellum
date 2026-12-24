// Generated from the card store by `just card header`: notes go below the end marker.
//! Beastrider Vanguard {1}{G}
//! Creature — Human Knight, 2/2
//!
//! {4}{G}: Look at the top three cards of your library. You may reveal a permanent card from among
//! them and put it into your hand. Put the rest on the bottom of your library in any order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeastriderVanguard
    .abilities(
        &[Ability::activated(Cost::mana(mana("{4}{G}"))).effect(&dig(
            you(),
            3,
            Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::PERMANENT))),
            LibraryOrder::Any,
        ))],
    )
    .card();
