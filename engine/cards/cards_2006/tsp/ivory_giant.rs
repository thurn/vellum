// Generated from the card store by `just card header`: notes go below the end marker.
//! Ivory Giant {5}{W}{W}
//! Creature — Giant, 3/4
//!
//! When this creature enters, tap all nonwhite creatures.
//! Suspend 5—{W} (Rather than cast this card from your hand, you may pay {W} and exile it with five
//! time counters on it. At the beginning of your upkeep, remove a time counter. When the last is
//! removed, you may cast it without paying its mana cost. It has haste.)
// End of the generated card header.
// Provisional (unread 0676d1f15574, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IvoryGiant
    .abilities(&[
        when_enters(&Effect::Tap(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Colors(Colors::WHITE)),
        ])))),
        Ability::suspend(5, mana("{W}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();
