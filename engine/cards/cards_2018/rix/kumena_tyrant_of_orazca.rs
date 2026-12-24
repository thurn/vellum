// Generated from the card store by `just card header`: notes go below the end marker.
//! Kumena, Tyrant of Orazca {1}{G}{U}
//! Legendary Creature — Merfolk Shaman, 2/4
//!
//! Tap another untapped Merfolk you control: Kumena can't be blocked this turn.
//! Tap three untapped Merfolk you control: Draw a card.
//! Tap five untapped Merfolk you control: Put a +1/+1 counter on each Merfolk you control.
// End of the generated card header.
// Provisional (unread 2bf9f774c375, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::KumenaTyrantOfOrazca
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Merfolk),
                    Filter::Whose(&Players::You),
                ]),
                other: true,
                measure: Measure::Count(1),
            },
        )]))
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Merfolk),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(3),
            },
        )]))
        .effect(&draw(you(), 1)),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Merfolk),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(5),
            },
        )]))
        .effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Merfolk),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
