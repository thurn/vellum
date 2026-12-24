// Generated from the card store by `just card header`: notes go below the end marker.
//! Squad Rallier {3}{W}
//! Creature — Human Scout, 3/4
//!
//! {2}{W}: Look at the top four cards of your library. You may reveal a creature card with power 2
//! or less from among them and put it into your hand. Put the rest on the bottom of your library in
//! a random order.
// End of the generated card header.
// Provisional (unread 949f750db72a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SquadRallier
    .abilities(
        &[Ability::activated(Cost::mana(mana("{2}{W}"))).effect(&dig(
            you(),
            4,
            Taken::Choose(&may_reveal_into_hand(Filter::All(&[
                Filter::Types(Types::CREATURE),
                power_at_most(2),
            ]))),
            LibraryOrder::Random,
        ))],
    )
    .card();
