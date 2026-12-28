// Generated from the card store by `just card header`: notes go below the end marker.
//! Jace, Reality Sculptor {3}{U}{U}
//! Legendary Planeswalker — Jace, loyalty 5
//!
//! +1: Empower Jace X, where X is the number of Islands you control.
//! −3: Until your next turn, whenever a creature attacks you or a planeswalker you control, it gets
//! -5/-0 until end of turn.
//! 0: Exile all but the bottom card of each opponent's library. Activate only if there are
//! twenty-five or more loyalty counters among Jaces you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Islands you control".
const YOUR_ISLANDS: Filter = Filter::All(&[Filter::Subtype(Subtype::Island), yours()]);

/// "Jaces you control".
const YOUR_JACES: Filter = Filter::All(&[Filter::Subtype(Subtype::Jace), yours()]);

pub static CARD: CardDef = Printed::JaceRealitySculptor
    .abilities(&[
        Ability::loyalty(1).effect(&Effect::Keyword(&KeywordEffect::EmpowerJace(
            Amount::Count(&permanents(YOUR_ISLANDS)),
        ))),
        Ability::loyalty(-3).effect(&grant_trigger(3)),
        Ability::loyalty(0)
            .only_if(&Condition::Compare(
                Amount::Counters(permanents(YOUR_JACES), CounterKind::Loyalty),
                Comparison::AtLeast,
                Amount::Fixed(25),
            ))
            .effect(&exile(all_but_bottom_of_library(&each_opponent(), 1))),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::Attacks,
                vellum_card::Subject::AttackingYouOrYourPlaneswalkers,
            )
            .until(Duration::UntilYourNextTurn),
        )
        .effect(&modify(
            that_card(),
            &[Modification::ModifyPt(-5, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&JACE_TOKEN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JACE: &str = Card::JaceRealitySculptor;
    const TOKEN: &str = JACE_TOKEN.name;
    const FOREST: &str = Card::Forest;
    const ISLAND: &str = Card::Island;

    /// `jaces` against an opponent with three cards in their library.
    const fn jaces(jaces: &'static [Permanent]) -> Scenario {
        Scenario::setup()
            .permanents(P0, jaces)
            .library(P1, &[FOREST, ISLAND, FOREST])
    }

    pub const SCENARIOS: &[Scenario] = &[
        jaces(&[
            Permanent::new(JACE).counters(CounterKind::Loyalty, 21),
            Permanent::token(TOKEN).counters(CounterKind::Loyalty, 4),
        ])
        .titled("Jace exiles all but the bottom card of the opponent's library")
        .actions(&[
            ME.activates(JACE, 2),
            Resolve,
            THEM.has(Zone::Exile, FOREST, 1),
            THEM.has(Zone::Exile, ISLAND, 1),
            THEM.has(Zone::Library, FOREST, 1),
        ]),
        jaces(&[
            Permanent::new(JACE).counters(CounterKind::Loyalty, 20),
            Permanent::token(TOKEN).counters(CounterKind::Loyalty, 4),
        ])
        // P0 may pass or activate the other two abilities of Jace or either of the token's.
        .titled("Jace can't exile a library with twenty-four loyalty counters among Jaces")
        .actions(&[ME.deciding(DecisionKind::Priority, 5)]),
    ];
}
