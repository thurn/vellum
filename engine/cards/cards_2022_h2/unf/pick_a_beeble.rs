// Generated from the card store by `just card header`: notes go below the end marker.
//! Pick-a-Beeble
//! Artifact — Attraction
//!
//! Visit — Roll a six-sided die. Put a number of luck counters on Pick-a-Beeble equal to the result
//! and create a Treasure token. Then if there are six or more luck counters on Pick-a-Beeble, claim
//! the prize!
//! Prize — Create two Treasure tokens, then sacrifice Pick-a-Beeble and open an Attraction.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::PickABeeble
    .abilities(&[visit(&sequence(&[
        Effect::roll_d(6, &[]),
        Effect::AddCounters {
            objects: this(),
            kind: CounterKind::Luck,
            count: Amount::ThatMany,
        },
        create_tokens(you(), &TREASURE, 1),
        if_then(
            Condition::Compare(
                Amount::Counters(this(), CounterKind::Luck),
                Comparison::AtLeast,
                Amount::Fixed(6),
            ),
            &Effect::claim_prize(&sequence(&[
                create_tokens(you(), &TREASURE, 2),
                sacrifice(this()),
                open_attractions(you(), 1),
            ])),
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::And, Join::StopThen, Join::Then, Join::And])
        .refers(&[(2, Reference::Name)])])
    .card()
    .creating(&[&TREASURE]);
