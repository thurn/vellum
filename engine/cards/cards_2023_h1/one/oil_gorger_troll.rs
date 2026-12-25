// Generated from the card store by `just card header`: notes go below the end marker.
//! Oil-Gorger Troll {3}{G}{G}
//! Creature — Phyrexian Troll Warrior, 3/4
//!
//! When this creature enters, you gain 3 life. Then if you control a permanent with an oil counter
//! on it, draw a card.
// End of the generated card header.
// Provisional (unread 43261c1da327, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OilGorgerTroll
    .abilities(&[when_enters(&sequence(&[
        gain_life(you(), 3),
        if_then(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    with_counter(CounterKind::Oil),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &draw(you(), 1),
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card();
