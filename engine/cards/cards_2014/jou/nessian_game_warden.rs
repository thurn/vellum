// Generated from the card store by `just card header`: notes go below the end marker.
//! Nessian Game Warden {3}{G}{G}
//! Creature — Beast, 4/5
//!
//! When this creature enters, look at the top X cards of your library, where X is the number of
//! Forests you control. You may reveal a creature card from among them and put it into your hand.
//! Put the rest on the bottom of your library in any order.
// End of the generated card header.
// Provisional (unread f030d460e883, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NessianGameWarden
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .effect(&dig_looking(
            you(),
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Forest),
                Filter::Whose(&Players::You),
            ]))),
            Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::CREATURE))),
            LibraryRest::Bottom(LibraryOrder::Any),
        ))])
    .card();
