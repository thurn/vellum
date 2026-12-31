// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Exhaustion {2}{W}{W}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Enchanted player can't cast more than one spell each turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CurseOfExhaustion
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::rule_change(&RuleChange {
            players: Players::Enchanted,
            what: Governed::SpellCap {
                spells: Filter::Any,
                limit: 1,
            },
            when: When::Never,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CURSE: &str = Card::CurseOfExhaustion;

    const fn castable(player: Player, available: bool) -> Action {
        Action::assert(Assertion::CastAvailable {
            player: player.seat(),
            zone: Zone::Hand,
            card: Prop::ColorlessCreature,
            available,
        })
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the enchanted player casts one spell each turn and you cast more")
            .battlefield(P0, &[Card::Plains; 4])
            .hand(P0, &[CURSE, Prop::ColorlessCreature])
            .hand(P1, &[Prop::ColorlessCreature; 2])
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(THEM),
                Resolve,
                castable(ME, true),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Prop::ColorlessCreature),
                Resolve,
                castable(THEM, false),
            ]),
        Scenario::new("testcurseofexhaustion2")
            .titled("Curse of Exhaustion lets its controller cast a second spell")
            .interaction(&["Lightning Bolt"])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    "Mountain", "Mountain", "Mountain", "Mountain", "Plains", "Plains",
                ],
            )
            .hand(
                P0,
                &["Curse of Exhaustion", "Lightning Bolt", "Lightning Bolt"],
            )
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, "Curse of Exhaustion"),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, "Lightning Bolt"),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::cast(P0, "Lightning Bolt"),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 14,
                }),
            ]),
    ];
}
