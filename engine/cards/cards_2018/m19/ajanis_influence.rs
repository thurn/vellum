// Generated from the card store by `just card header`: notes go below the end marker.
//! Ajani's Influence {2}{W}{W}
//! Sorcery
//!
//! Put two +1/+1 counters on target creature.
//! Look at the top five cards of your library. You may reveal a white card from among them and put
//! it into your hand. Put the rest on the bottom of your library in a random order.
// End of the generated card header.
// Phase draft c4fef9bdf8d9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AjanisInfluence
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 2),
            dig(
                you(),
                5,
                Taken::Choose(&may_reveal_into_hand(Filter::Colors(Colors::WHITE))),
                LibraryOrder::Random,
            ),
        ]))])
    .card();
