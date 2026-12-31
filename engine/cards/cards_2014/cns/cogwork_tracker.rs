// Generated from the card store by `just card header`: notes go below the end marker.
//! Cogwork Tracker {4}
//! Artifact Creature — Dog Construct, 4/4
//!
//! Reveal this card as you draft it and note the player who passed it to you.
//! This creature attacks each combat if able.
//! This creature attacks a player you noted for cards named Cogwork Tracker each combat if able.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CogworkTracker
    .abilities(&[
        Ability::drafting(&Drafting::RevealAndNotePasser),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::NotedInDraft(Card::CogworkTracker),
            what: Governed::AttacksPlayerIfAble(Objects::This),
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TRACKER: &str = Card::CogworkTracker;

    const fn noted(players: u8) -> DraftNotes {
        DraftNotes {
            card: Card::CogworkTracker,
            players,
            ..DraftNotes::NONE
        }
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("With no player noted, Cogwork Tracker still attacks each combat")
            .battlefield(P0, &[TRACKER])
            .actions(&[advance_to(1, TurnStep::PostcombatMain), THEM.life(16)]),
        Scenario::new("It attacks a player its controller noted")
            .seats(3)
            .noted_draft(P0, &[noted(1 << 2)])
            .battlefield(P0, &[TRACKER])
            .actions(&[
                advance_to(1, TurnStep::PostcombatMain),
                Player(P1).life(20),
                Player(P2).life(16),
            ]),
        // Attacking any one of the noted players obeys the requirement, and attacking a player
        // who was not noted obeys one requirement fewer.
        Scenario::new("With two players noted, it attacks one of them")
            .seats(4)
            .noted_draft(P0, &[noted(1 << 2 | 1 << 3)])
            .battlefield(P0, &[TRACKER])
            .actions(&[
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P3 }),
                advance_to(1, TurnStep::PostcombatMain),
                Player(P1).life(20),
                Player(P2).life(20),
                Player(P3).life(16),
            ]),
        Scenario::new("A stolen Cogwork Tracker attacks the player its new controller noted")
            .interaction(&[Card::ActOfTreason])
            .seats(3)
            .noted_draft(P0, &[noted(1 << 2)])
            .noted_draft(P1, &[noted(1 << 0)])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[TRACKER])
            .hand(P1, &[Card::ActOfTreason])
            .battlefield(P1, &[Card::Mountain; 3])
            .actions(&[
                THEM.casts(Card::ActOfTreason),
                Resolve,
                advance_to(2, TurnStep::PostcombatMain),
                Player(P0).life(16),
                Player(P2).life(20),
            ]),
    ];
}
