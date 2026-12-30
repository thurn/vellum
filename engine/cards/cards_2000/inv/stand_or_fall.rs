// Generated from the card store by `just card header`: notes go below the end marker.
//! Stand or Fall {3}{R}
//! Enchantment
//!
//! At the beginning of combat on your turn, for each defending player, separate all creatures that
//! player controls into two piles and that player chooses one. Only creatures in the chosen piles
//! can block this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StandOrFall
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                separate_permanents_for(
                    each_opponent(),
                    creature(),
                    Some(vellum_card::prompt::PileConsequence::Block),
                ),
                change_rule(
                    &RuleChange {
                        players: Players::EachOpponent,
                        what: Governed::OnlyTheseBlock(those()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// The player takes the first pile, of the creatures picked, or the second, of the rest.
    const fn takes(player: Player, pile: u64) -> Action {
        player.answers(DecisionKind::Mode, Pick::Number { n: pile })
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Only creatures in the pile their controller chose block")
            .battlefield(P0, &[Card::StandOrFall, Prop::GreenWhiteCreature])
            .battlefield(P1, &[Prop::GreenCreature, Prop::Vanilla])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.picks_up_to(Prop::GreenCreature),
                ME.done_picking(),
                takes(THEM, 0),
                ME.attacks_with(Prop::GreenWhiteCreature),
                THEM.deciding(DecisionKind::Blocker, 2),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.controls(Prop::GreenCreature, 0),
                THEM.life(20),
            ]),
        Scenario::new("A creature outside the chosen pile is refused as a blocker")
            .battlefield(P0, &[Card::StandOrFall, Prop::GreenWhiteCreature])
            .battlefield(P1, &[Prop::GreenCreature, Prop::Vanilla])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.picks_up_to(Prop::GreenCreature),
                ME.done_picking(),
                takes(THEM, 0),
                ME.attacks_with(Prop::GreenWhiteCreature),
                THEM.deciding(DecisionKind::Blocker, 2),
            ]),
        Scenario::new("An empty pile stops every block")
            .battlefield(P0, &[Card::StandOrFall, Prop::GreenWhiteCreature])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.done_picking(),
                takes(THEM, 0),
                ME.attacks_with(Prop::GreenWhiteCreature),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(17),
            ]),
        Scenario::new("Each opponent chooses one of their own piles in turn order")
            .seats(3)
            .battlefield(P0, &[Card::StandOrFall, Prop::GreenWhiteCreature])
            .battlefield(P1, &[Prop::GreenCreature])
            .battlefield(P2, &[Prop::Vanilla])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.picks_up_to(Prop::GreenCreature),
                takes(THEM, 1),
                ME.picks_up_to(Prop::Vanilla),
                takes(Player(P2), 0),
                ME.attacks_with(Prop::GreenWhiteCreature),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(17),
            ]),
    ];
}
