// Generated from the card store by `just card header`: notes go below the end marker.
//! Archfiend of Ifnir {3}{B}{B}
//! Creature — Demon, 5/4
//!
//! Flying
//! Whenever you cycle or discard another card, put a -1/-1 counter on each creature your opponents
//! control.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 797446d717dc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchfiendOfIfnir
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Discards,
                    vellum_card::Subject::Another(Filter::Any),
                )
                .whose(Players::You)
            },
        )
        .effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            CounterKind::MinusOne,
            1,
        )),
        Ability::cycling(mana("{2}")),
    ])
    .card();
