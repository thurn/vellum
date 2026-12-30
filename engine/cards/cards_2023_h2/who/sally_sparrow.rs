// Generated from the card store by `just card header`: notes go below the end marker.
//! Sally Sparrow {2}{W}{U}
//! Legendary Creature — Human Detective, 2/3
//!
//! You may cast creature spells as though they had flash.
//! Whenever one or more other creatures you control leave the battlefield, investigate. This
//! ability triggers only once each turn. (Create a Clue token. It's an artifact with "{2},
//! Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CLUE, investigate};
use vellum_card::Subject;

pub static CARD: CardDef = Printed::SallySparrow
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastSpells(Filter::Types(Types::CREATURE)),
            when: When::AsInstant,
        }),
        Ability::triggered(
            &Trigger::of(TriggerEvent::Leaves, Subject::Another(creature()))
                .whose(Players::You)
                .batched(),
        )
        .triggers_once_each_turn()
        .effect(&investigate()),
    ])
    .card()
    .creating(&[&CLUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::CLUE_TOKEN;

    const SALLY: &str = Card::SallySparrow;
    const WRATH: &str = Card::DayOfJudgment;
    const UNSUMMON: &str = Card::Unsummon;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Two creatures that die at the same time as Sally Sparrow make one Clue")
            .interaction(&[WRATH])
            .battlefield(
                P0,
                &[
                    SALLY,
                    Prop::Vanilla,
                    Prop::GreenCreature,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[WRATH])
            .actions(&[
                ME.casts(WRATH),
                Resolve,
                stack(1),
                Resolve,
                stack(0),
                ME.controls(CLUE_TOKEN, 1),
            ]),
        Scenario::new(
            "A creature returned to hand makes a Clue, and a second one that turn doesn't",
        )
        .interaction(&[UNSUMMON])
        .battlefield(
            P0,
            &[
                SALLY,
                Prop::Vanilla,
                Prop::GreenCreature,
                Card::Island,
                Card::Island,
            ],
        )
        .hand(P0, &[UNSUMMON, UNSUMMON])
        .actions(&[
            ME.casts(UNSUMMON),
            ME.targets(Prop::Vanilla),
            Resolve,
            stack(1),
            Resolve,
            ME.controls(CLUE_TOKEN, 1),
            ME.casts(UNSUMMON),
            ME.targets(Prop::GreenCreature),
            Resolve,
            stack(0),
            ME.controls(CLUE_TOKEN, 1),
        ]),
    ];
}
