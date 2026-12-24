// Generated from the card store by `just card header`: notes go below the end marker.
//! Mazemind Tome {2}
//! Artifact — Book
//!
//! {T}, Put a page counter on this artifact: Scry 1. (Look at the top card of your library. You may
//! put that card on the bottom.)
//! {2}, {T}, Put a page counter on this artifact: Draw a card.
//! When there are four or more page counters on this artifact, exile it. If you do, you gain 4
//! life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MazemindTome
    .abilities(&[
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::put_on_this(CounterKind::Page, 1),
        ]))
        .effect(&scry(you(), 1)),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::TAP, CostPart::put_on_this(CounterKind::Page, 1)],
        ))
        .effect(&draw(you(), 1)),
        Ability::triggered(&Trigger::state(&Condition::Compare(
            Amount::Counters(Objects::This, CounterKind::Page),
            Comparison::AtLeast,
            Amount::Fixed(4),
        )))
        .effect(&sequence(&[
            exile(this()),
            if_then(Condition::Did, &gain_life(you(), 4)),
        ])),
    ])
    .card();
