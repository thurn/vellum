// Generated from the card store by `just card header`: notes go below the end marker.
//! Carth the Lion {2}{B}{G}
//! Legendary Creature — Human Warrior, 3/5
//!
//! Whenever Carth enters or a planeswalker you control dies, look at the top seven cards of your
//! library. You may reveal a planeswalker card from among them and put it into your hand. Put the
//! rest on the bottom of your library in a random order.
//! Planeswalkers' loyalty abilities you activate cost an additional [+1] to activate.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LOOK: Effect = dig(
    you(),
    7,
    Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::PLANESWALKER))),
    LibraryOrder::Random,
);

const PLANESWALKER_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::PLANESWALKER),
        Filter::Whose(&Players::You),
    ])),
);

const ENTERS_OR_DIES: Trigger = Trigger::ENTERS.also(&PLANESWALKER_DIES);

pub static CARD: CardDef = Printed::CarthTheLion
    .abilities(&[
        Ability::triggered(&ENTERS_OR_DIES).effect(&LOOK),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::LoyaltyCosts(1),
            when: When::AsUsual,
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARTH: &str = Card::CarthTheLion;
    const UGIN: &str = Card::UginEyeOfTheStorms;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Carth adds one to a plus loyalty cost")
            .interaction(&[UGIN])
            .battlefield(P0, &[CARTH])
            .permanents(
                P0,
                &[Permanent::new(UGIN).counters(CounterKind::Loyalty, 7)],
            )
            .library(P0, &[Card::Island, Card::Plains])
            .actions(&[
                ME.activates(UGIN, 2),
                Resolve,
                ME.life(23),
                ME.has_loyalty(UGIN, 10),
            ]),
        Scenario::new("Carth makes a zero loyalty cost add a counter")
            .interaction(&[UGIN])
            .battlefield(P0, &[CARTH])
            .permanents(
                P0,
                &[Permanent::new(UGIN).counters(CounterKind::Loyalty, 7)],
            )
            .actions(&[
                ME.activates(UGIN, 3),
                Resolve,
                ME.mana(ManaColor::Colorless, 3),
                ME.has_loyalty(UGIN, 8),
            ]),
        // CR 606.6: the addition counts toward whether a minus ability can be activated.
        Scenario::new("Carth lets Ugin pay eleven with ten counters")
            .interaction(&[UGIN])
            .battlefield(P0, &[CARTH])
            .permanents(
                P0,
                &[Permanent::new(UGIN).counters(CounterKind::Loyalty, 10)],
            )
            .library(P0, &[Card::Island, Card::Plains])
            .actions(&[ME.activates(UGIN, 4), ME.has(Zone::Graveyard, UGIN, 1)]),
    ];
}
