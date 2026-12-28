// Generated from the card store by `just card header`: notes go below the end marker.
//! The Phasing of Zhalfir {2}{U}{U}
//! Enchantment — Saga
//!
//! Read ahead (Choose a chapter and start with that many lore counters. Add one after your draw
//! step. Skipped chapters don't trigger. Sacrifice after III.)
//! I, II — Another target nonland permanent phases out. It can't phase in for as long as you
//! control this Saga.
//! III — Destroy all creatures. For each creature destroyed this way, its controller creates a 2/2
//! black Phyrexian creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: The Phasing of Zhalfir
static PHYREXIAN: CardDef = Token::PhyrexianToken.card();

const PHASE: Effect = sequence(&[
    phase_out(target()),
    Effect::ChangeRule {
        rule: &RuleChange {
            players: Players::You,
            what: Governed::CantPhaseIn(target()),
            when: When::Never,
        },
        duration: Duration::WhileSource(SourceBound::YOU_CONTROL),
    },
]);

pub static CARD: CardDef = Printed::ThePhasingOfZhalfir
    .keywords(Keywords::READ_AHEAD)
    .abilities(&[
        Ability::chapters::<1, 2>()
            .target(&TargetSpec::permanent(Filter::Not(&land())).other())
            .effect(&PHASE),
        Ability::chapter(3).effect(&sequence(&[
            destroy(permanents(creature())),
            for_each_player(
                each_player(),
                &create_tokens_arriving(
                    that_player(),
                    &PHYREXIAN,
                    Amount::ThoseOf(that_player()),
                    Arrival::NONE,
                ),
            ),
        ])),
    ])
    .card()
    .creating(&[&PHYREXIAN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ZHALFIR: &str = Card::ThePhasingOfZhalfir;
    const TOKEN: &str = "Phyrexian Token";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("chapter III gives each player a token for each creature they lost")
            .hand(P0, &[ZHALFIR])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Prop::Flier,
                    Prop::Vanilla,
                ],
            )
            .library(P0, &[Card::Island; 3])
            .battlefield(P1, &[Prop::Vanilla])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                ME.casts(ZHALFIR),
                Resolve,
                ME.starts_on_chapter(3),
                Resolve,
                ME.controls(Prop::Flier, 0),
                ME.controls(Prop::Vanilla, 0),
                THEM.controls(Prop::Vanilla, 0),
                ME.controls(TOKEN, 2),
                THEM.controls(TOKEN, 1),
            ]),
        Scenario::new("chapter I phases out a permanent that stays out over its untap step")
            .hand(P0, &[ZHALFIR])
            .battlefield(
                P0,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .library(P0, &[Card::Island; 3])
            .battlefield(P1, &[Prop::Vanilla])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                ME.casts(ZHALFIR),
                Resolve,
                ME.starts_on_chapter(1),
                Resolve,
                THEM.controls(Prop::Vanilla, 0),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.controls(Prop::Vanilla, 0),
            ]),
    ];
}
