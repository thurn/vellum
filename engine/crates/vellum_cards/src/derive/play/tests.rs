//! Generated runs that must replay as written.

use vellum_card::prelude::*;
use vellum_engine::{CardTable, DecisionKind};
use vellum_scenario::{Action, Live, P0, P1, Pick, Scenario, prelude::ME};

use super::{Answers, Run, Stimulus, TURN, Walk, props, walk};
use crate::CARDS;

const ATTACKER_NAME: &str = "Graveyard Attacker";
static ATTACKER: CardDef = Face::EMPTY
    .named(ATTACKER_NAME)
    .types(Types::CREATURE)
    .power_toughness(5, 5)
    .abilities(&[whenever_attacks(&sequence(&[
        may_choose(
            you(),
            cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::CREATURE),
            ),
            Prompt::new(Purpose::Choose).most(1),
        ),
        return_to_hand(those()),
    ]))])
    .card();

#[test]
fn generated_combat_replays_opponent_priority_after_a_forced_pick() {
    const CREATURE: &str = props::VANILLA.card;
    const LAND: &str = props::NONBASIC_LAND.card;
    static TEST_CARDS: &[&CardDef] = &[&ATTACKER];
    let cards = Box::leak(Box::new(CardTable::overriding(&CARDS, TEST_CARDS)));
    let scenario = Scenario::new("An attack trigger returns a creature before blockers")
        .at(TURN, P0, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[ATTACKER_NAME])
        .graveyard(P0, &[CREATURE])
        .battlefield(P1, &[CREATURE, LAND, LAND, LAND])
        .hand(P1, &[props::REMOVAL.card]);
    let mut live = Live::new(cards, &scenario).unwrap();
    for action in [
        Action::pass(P1),
        ME.attacks_with(ATTACKER.name),
        Action::Resolve,
        ME.yes(),
    ] {
        live.act(action).unwrap();
    }
    let prefix = live.actions().len();
    let to_end = Stimulus::PassUntil(TURN, TurnStep::EndOfCombat);
    // The second script is already at its first stop when the trigger has resolved.
    let reached = Stimulus::PassUntil(TURN, TurnStep::DeclareAttackers);
    for stimuli in [&[to_end][..], &[reached, to_end]] {
        let live = live.clone();
        let from = Walk {
            run: Run {
                actions: live.actions().to_vec(),
                touched: true,
                unordered: false,
                unavailable: false,
            },
            live,
            next: 0,
            last_turn: super::LAST_TURN,
            trigger_order: Vec::new(),
        };
        let mut actions = walk(
            &ATTACKER,
            stimuli,
            from,
            None,
            &mut Answers::new(),
            &mut Vec::new(),
        )
        .unwrap()
        .run
        .actions;
        actions.push(ME.has(Zone::Hand, CREATURE, 1));
        let actions = actions.leak();
        vellum_scenario::run(cards, &scenario.actions(actions)).unwrap();
        assert!(
            matches!(
                actions[prefix..],
                [
                    Action::Answer {
                        player: P1,
                        kind: DecisionKind::Priority,
                        pick: Pick::Pass
                    },
                    Action::Answer {
                        player: P1,
                        kind: DecisionKind::Blocker,
                        ..
                    },
                    ..
                ]
            ),
            "{actions:?}"
        );
    }
}

const SCHOLAR_NAME: &str = "Combat Scholar";
static SCHOLAR: CardDef = Face::EMPTY
    .named(SCHOLAR_NAME)
    .types(Types::CREATURE)
    .power_toughness(2, 2)
    .abilities(&[
        // Hexproof until it connects, so the opponent's removal has no target before
        // combat damage, and nobody is asked anything until the trigger is on the stack.
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Not(&Condition::Is(
                Objects::This,
                Filter::HasDealtDamage,
            ))),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
    ])
    .card();

#[test]
fn generated_combat_replays_a_damage_trigger_nobody_was_asked_about_before() {
    const LAND: &str = props::NONBASIC_LAND.card;
    static TEST_CARDS: &[&CardDef] = &[&SCHOLAR];
    let cards = Box::leak(Box::new(CardTable::overriding(&CARDS, TEST_CARDS)));
    let scenario = Scenario::new("An unblocked attacker draws a card")
        .at(TURN, P0, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[SCHOLAR_NAME])
        .library(P0, &[props::VANILLA.card])
        .battlefield(P1, &[LAND, LAND, LAND])
        .hand(P1, &[props::REMOVAL.card]);
    let mut live = Live::new(cards, &scenario).unwrap();
    live.act(ME.attacks_with(SCHOLAR_NAME)).unwrap();
    let from = Walk {
        run: Run {
            actions: live.actions().to_vec(),
            touched: true,
            unordered: false,
            unavailable: false,
        },
        live,
        next: 0,
        last_turn: TURN,
        trigger_order: Vec::new(),
    };
    let stimuli = [Stimulus::PassUntil(TURN, TurnStep::EndOfCombat)];
    let walked = walk(
        &SCHOLAR,
        &stimuli,
        from,
        None,
        &mut Answers::new(),
        &mut Vec::new(),
    )
    .unwrap();
    let mut replay = Live::new(cards, &scenario).unwrap();
    for &action in &walked.run.actions {
        replay.act(action).unwrap();
    }
}
