// Generated from the card store by `just card header`: notes go below the end marker.
//! Teferi's Moat {3}{W}{U}
//! Enchantment
//!
//! As this enchantment enters, choose a color.
//! Creatures of the chosen color without flying can't attack you.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BARRED: [Filter; 3] = [
    Filter::Types(Types::CREATURE),
    Filter::Chosen(ChosenKind::Color),
    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
];

pub static CARD: CardDef = Printed::TeferisMoat
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackYou(permanents(Filter::All(&BARRED))),
            when: When::Never,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MOAT: &str = Card::TeferisMoat;
    const BEARS: &str = Card::GrizzlyBears;
    const LANDS: [&str; 5] = [
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Island,
        Card::Island,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        // "Can't attack you" leaves its planeswalkers open to attack.
        Scenario::new(
            "Teferi's Moat keeps the chosen color off its controller, not a planeswalker",
        )
        .battlefield(P0, &LANDS)
        .permanents(
            P0,
            &[Permanent::new(Prop::Planeswalker).counters(CounterKind::Loyalty, 3)],
        )
        .hand(P0, &[MOAT])
        .library(P1, &[Card::Island])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(MOAT),
            Resolve,
            ME.chooses_color(Colors::GREEN),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            advance_to(2, TurnStep::CombatDamage),
            ME.life(20),
            ME.has_loyalty(Prop::Planeswalker, 1),
        ]),
        Scenario::new("Teferi's Moat lets a creature of another color attack")
            .battlefield(P0, &LANDS)
            .hand(P0, &[MOAT])
            .library(P1, &[Card::Island])
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.casts(MOAT),
                Resolve,
                ME.chooses_color(Colors::RED),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(BEARS),
                advance_to(2, TurnStep::CombatDamage),
                ME.life(18),
            ]),
    ];
}
