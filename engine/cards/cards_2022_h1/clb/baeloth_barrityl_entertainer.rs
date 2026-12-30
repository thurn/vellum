// Generated from the card store by `just card header`: notes go below the end marker.
//! Baeloth Barrityl, Entertainer {4}{R}
//! Legendary Creature — Elf Shaman, 2/5
//!
//! Creatures your opponents control with power less than Baeloth Barrityl's power are goaded. (They
//! attack each combat if able and attack a player other than you if able.)
//! Whenever a goaded attacking or blocking creature dies, you create a Treasure token.
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
use vellum_card::phrases::attacking_or_blocking;

/// "Creatures your opponents control with power less than Baeloth Barrityl's power."
const OUTSHONE: Objects = permanents(Filter::All(&[
    creature(),
    Filter::Whose(&Players::EachOpponent),
    Filter::stat(Stat::Power, Comparison::LessThan, StatValue::SourcePower),
]));

pub static CARD: CardDef = Printed::BaelothBarritylEntertainer
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::GoadedMatching(OUTSHONE),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            vellum_card::Subject::A(Filter::All(&[attacking_or_blocking(), Filter::Goaded])),
        ))
        .effect(&create_tokens(you(), &TREASURE, 1)),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BAELOTH: &str = Card::BaelothBarritylEntertainer;
    const PRISON: &str = Card::GhostlyPrison;
    const TREASURE: &str = "Treasure Token";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A goaded creature that dies blocking makes a Treasure")
            .battlefield(P0, &[BAELOTH])
            .battlefield(P1, &[Prop::ColorlessCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BAELOTH),
                THEM.chooses(DecisionKind::Blocker, Prop::ColorlessCreature),
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(TREASURE, 1),
            ]),
        Scenario::new("A goaded creature's controller need not pay to attack")
            .interaction(&[PRISON])
            .battlefield(P0, &[BAELOTH, PRISON])
            .battlefield(P1, &[Prop::ColorlessCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
                THEM.tapped(Prop::ColorlessCreature, 0),
            ]),
    ];
}
