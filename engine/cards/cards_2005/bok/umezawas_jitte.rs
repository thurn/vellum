// Generated from the card store by `just card header`: notes go below the end marker.
//! Umezawa's Jitte {2}
//! Legendary Artifact — Equipment
//!
//! Whenever equipped creature deals combat damage, put two charge counters on Umezawa's Jitte.
//! Remove a charge counter from Umezawa's Jitte: Choose one —
//! • Equipped creature gets +2/+2 until end of turn.
//! • Target creature gets -1/-1 until end of turn.
//! • You gain 2 life.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::UmezawasJitte
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Anything,
        ))
        .effect(&add_counters(this(), CounterKind::Charge, 2)),
        Ability::activated_modal(
            Cost::of_parts(&[CostPart::remove(CounterKind::Charge)]),
            &Modal::choose_one(&[
                Mode::new(
                    &modify(
                        Objects::AttachedTo,
                        &[Modification::ModifyPt(2, 2)],
                        Duration::EndOfTurn,
                    ),
                    &[],
                ),
                Mode::new(
                    &modify(
                        target(),
                        &[Modification::ModifyPt(-1, -1)],
                        Duration::EndOfTurn,
                    ),
                    &[TargetSpec::permanent(creature())],
                ),
                Mode::new(&gain_life(you(), 2), &[]),
            ]),
        ),
        Ability::equip(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JITTE: &str = Card::UmezawasJitte;
    const GIANT: &str = Card::HillGiant;
    const BEARS: &str = Card::GrizzlyBears;
    const MAMMOTH: &str = Card::WarMammoth;

    pub const SCENARIOS: &[Scenario] = &[
        // Combat damage to both blockers is dealt at once (see CR 510.2).
        Scenario::new("damage to two blockers at once puts two counters on it, not four")
            .battlefield(P0, &[JITTE, GIANT, Card::Mountain, Card::Mountain])
            .battlefield(P1, &[BEARS, BEARS])
            .actions(&[
                ME.activates(JITTE, 2),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(GIANT),
                THEM.chooses(DecisionKind::Blocker, BEARS),
                THEM.chooses(DecisionKind::Blocker, BEARS),
                advance_to(1, TurnStep::PostcombatMain),
                ME.counters(JITTE, CounterKind::Charge, 2),
            ]),
        // The blocker's and the player's damage from a trampler is one time too (see CR 510.2).
        Scenario::new("a blocked trampler that also hits the player puts two counters on it")
            .battlefield(P0, &[JITTE, MAMMOTH, Card::Mountain, Card::Mountain])
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.activates(JITTE, 2),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(MAMMOTH),
                THEM.chooses(DecisionKind::Blocker, BEARS),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(19),
                ME.counters(JITTE, CounterKind::Charge, 2),
            ]),
        Scenario::new(
            "Umezawa's Jitte gets counters when its bearer deals combat damage to Wall of Blossoms",
        )
        .interaction(&[Card::WallOfBlossoms, Card::FelixFiveBoots])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                "Felix Five-Boots",
                "Umezawa's Jitte",
                "Swamp",
                "Swamp",
                "Elite Vanguard",
                "Raging Goblin",
            ],
        )
        .library(P0, &["Island"; 20])
        .battlefield(P1, &["Wall of Blossoms"])
        .library(P1, &["Island"; 20])
        .actions(&[
            Action::activate(P0, "Umezawa's Jitte", 2),
            Action::choose(P0, DecisionKind::Target, "Elite Vanguard"),
            Action::choose(P0, DecisionKind::Attacker, "Elite Vanguard"),
            Action::choose(P0, DecisionKind::Attacker, "Raging Goblin"),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::choose(P1, DecisionKind::Blocker, "Wall of Blossoms"),
            Action::choose(P1, DecisionKind::BlockTarget, "Elite Vanguard"),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::CombatDamage,
            },
            Action::assert(Assertion::Stack { count: 1 }),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PostcombatMain,
            },
            Action::assert(Assertion::Counters {
                player: P0,
                card: "Umezawa's Jitte",
                kind: CounterKind::Charge,
                count: 2,
            }),
        ]),
    ];
}
