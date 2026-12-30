// Generated from the card store by `just card header`: notes go below the end marker.
//! Argothian Wurm {3}{G}
//! Creature — Wurm, 6/6
//!
//! Trample
//! When this creature enters, any player may sacrifice a land of their choice. If a player does,
//! put this creature on top of its owner's library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArgothianWurm
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&for_each_player(
        each_player(),
        &sequence(&[
            may_pay_cost(
                that_player(),
                Cost::part(&CostPart::sacrifice(Filter::Types(Types::LAND))),
            ),
            if_then(
                Condition::Did,
                &put_into_library(this(), LibraryPosition::Top),
            ),
        ]),
    ))])
    .card();
