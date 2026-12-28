// Generated from the card store by `just card header`: notes go below the end marker.
//! Last Light of Durin's Day {1}{R}
//! Enchantment
//!
//! Whenever a Mountain you control enters, put a quest counter on this enchantment. If it has six
//! or more quest counters on it, sacrifice it. If you do, search your hand and/or library for a
//! Dragon card and put it onto the battlefield. If you search your library this way, shuffle.
//! Mountaincycling {2} ({2}, Discard this card: Search your library for a Mountain card, reveal it,
//! put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LastLightOfDurinsDay
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::A(Filter::All(&[Filter::Subtype(Subtype::Mountain), yours()])),
        ))
        .effect(&sequence(&[
            add_counters(this(), CounterKind::Quest, 1),
            if_then(
                Condition::Compare(
                    Amount::Counters(this(), CounterKind::Quest),
                    Comparison::AtLeast,
                    Amount::Fixed(6),
                ),
                &sequence(&[
                    sacrifice(this()),
                    if_then(
                        Condition::Did,
                        &Effect::SearchZones {
                            searcher: you(),
                            owner: &Players::You,
                            zones: &[Zone::Hand, Zone::Library],
                            filter: Filter::Subtype(Subtype::Dragon),
                            count: Amount::Fixed(1),
                            found: Found::OntoBattlefield,
                            either: true,
                        },
                    ),
                ]),
            ),
        ])),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Mountain)),
        ),
    ])
    .card();
