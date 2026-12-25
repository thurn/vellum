// Generated from the card store by `just card header`: notes go below the end marker.
//! Munda's Vanguard {4}{W}
//! Creature — Kor Knight Ally, 3/3
//!
//! Cohort — {T}, Tap an untapped Ally you control: Put a +1/+1 counter on each creature you
//! control.
// End of the generated card header.
// Provisional (unread 85f224422477, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::MundasVanguard
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Ally),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(1),
            },
        ),
    ]))
    .effect(&add_counters(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        CounterKind::PlusOne,
        1,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Cohort")])
    .card();
