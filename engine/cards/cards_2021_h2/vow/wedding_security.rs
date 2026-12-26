// Generated from the card store by `just card header`: notes go below the end marker.
//! Wedding Security {3}{B}{B}
//! Creature — Vampire Soldier, 4/4
//!
//! Whenever this creature attacks, you may sacrifice a Blood token. If you do, put a +1/+1 counter
//! on this creature and draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeddingSecurity
    .abilities(&[whenever_attacks(&sequence(&[
        may(
            you(),
            &sacrifice_chosen(
                you(),
                Filter::All(&[Filter::Subtype(Subtype::Blood), Filter::Token]),
                1,
            ),
        ),
        if_then(
            Condition::Did,
            &sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                draw(you(), 1),
            ]),
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::And])
        .refers(&[(1, Reference::Name)])])
    .card();
