//! Block lines as seen from both sides of the table.

use crate::common::views;
use vellum_session::script::Follow;

use vellum_cards::{names, props::Prop};
use vellum_scenario::prelude::{
    DecisionKind, ME, P0, P1, Resolve, Scenario, THEM, TurnStep, advance_to,
};

const MULTIPLE: &Scenario = &Scenario::new("One blocker faces two attackers")
    .battlefield(P0, &[Prop::Vanilla, names::SAVANNAH_LIONS])
    .battlefield(P1, &[names::PALACE_GUARD])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(Prop::Vanilla),
        ME.attacks_with(names::SAVANNAH_LIONS),
        THEM.chooses(DecisionKind::Blocker, names::PALACE_GUARD),
        THEM.chooses(DecisionKind::BlockTarget, Prop::Vanilla),
        THEM.chooses(DecisionKind::Blocker, names::PALACE_GUARD),
        THEM.chooses(DecisionKind::DamageDivision, names::SAVANNAH_LIONS),
        advance_to(1, TurnStep::CombatDamage),
    ]);

const EXCHANGE: &Scenario = &Scenario::new("Two blockers exchange their attackers")
    .battlefield(
        P0,
        &[names::SORROWS_PATH, names::CRAW_WURM, names::HILL_GIANT],
    )
    .battlefield(P1, &[names::WALL_OF_STONE, Prop::GreenCreature])
    .actions(&[
        ME.attacks_with(names::CRAW_WURM),
        ME.attacks_with(names::HILL_GIANT),
        THEM.chooses(DecisionKind::Blocker, names::WALL_OF_STONE),
        THEM.chooses(DecisionKind::BlockTarget, names::CRAW_WURM),
        THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
        THEM.chooses(DecisionKind::BlockTarget, names::HILL_GIANT),
        ME.activates(names::SORROWS_PATH, 0),
        ME.targets(Prop::GreenCreature),
        Resolve,
        Resolve,
        advance_to(1, TurnStep::PostcombatMain),
        ME.life(18),
    ]);

const ILLEGAL: &Scenario = &Scenario::new("One blocker cannot block a flier")
    .battlefield(
        P0,
        &[names::SORROWS_PATH, names::CRAW_WURM, names::SERRA_ANGEL],
    )
    .battlefield(P1, &[names::GIANT_SPIDER, Prop::GreenCreature])
    .actions(&[
        ME.attacks_with(names::CRAW_WURM),
        ME.attacks_with(names::SERRA_ANGEL),
        THEM.chooses(DecisionKind::Blocker, names::GIANT_SPIDER),
        THEM.chooses(DecisionKind::BlockTarget, names::SERRA_ANGEL),
        THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
        ME.activates(names::SORROWS_PATH, 0),
        ME.targets(Prop::GreenCreature),
        Resolve,
        Resolve,
        advance_to(1, TurnStep::PostcombatMain),
    ]);

/// Each pair counts the lines that end and begin in a single beat.
fn check_blocks(scenario: &Scenario, expected: &[(usize, usize)]) {
    let name = scenario.name;
    let game = views(scenario, |_, _, _| {});
    for seat in 0..2 {
        let mut follow = Follow::default();
        let mut blocks = Vec::new();
        let mut changes = Vec::new();
        for pair in &game {
            let view = &pair[seat];
            follow.play(view).expect("live script plays");
            let script = view.script.as_ref().expect("script").to_string();
            let mut change = (0, 0);
            for line in script.lines() {
                if !line.starts_with("& ") && change != (0, 0) {
                    changes.push(change);
                    change = (0, 0);
                }
                let line = line.trim_start_matches("& ");
                if let Some(edge) = line.strip_prefix("-point block ") {
                    let index = blocks
                        .iter()
                        .position(|b| b == edge)
                        .expect("existing block");
                    blocks.remove(index);
                    change.0 += 1;
                }
                if let Some(edge) = line.strip_prefix("+point block ") {
                    blocks.push(edge.to_owned());
                    change.1 += 1;
                }
            }
            if change != (0, 0) {
                changes.push(change);
            }
            let reset = follow.restart(view).expect("restart").to_string();
            let mut restored: Vec<_> = reset
                .lines()
                .filter_map(|line| line.trim_start_matches("& ").strip_prefix("+point block "))
                .collect();
            blocks.sort();
            restored.sort_unstable();
            assert_eq!(blocks, restored, "{name}, seat {seat}");
        }
        assert_eq!(changes, expected, "{name}, seat {seat}");
    }
}

#[test]
fn one_blocker_has_a_line_to_each_attacker() {
    check_blocks(MULTIPLE, &[(0, 1), (0, 1), (2, 0)]);
}

#[test]
fn only_a_legal_exchange_replaces_both_lines() {
    check_blocks(EXCHANGE, &[(0, 1), (0, 1), (2, 2), (1, 0), (1, 0)]);
    check_blocks(ILLEGAL, &[(0, 1), (0, 1), (2, 0)]);
}

/// With no priority stop before damage the script cannot recover the intervening
/// blocks from the last view, which may already show the creatures in graveyards.
#[test]
fn an_exchange_before_damage_survives_a_single_update() {
    use vellum_session::script::{Heard, Screen};

    let frames = crate::common::views_heard(EXCHANGE, |_, _, _| {});
    for seat in 0..2 {
        let mut screen = Screen::default();
        let (shown, rest) = frames.split_at(9);
        for pair in shown {
            let (view, heard) = &pair[seat];
            screen.script(view, heard);
        }
        let mut merged = Heard::default();
        let mut events = Vec::new();
        for pair in &rest[..3] {
            let (view, heard) = &pair[seat];
            let offset = events.len();
            merged
                .moves
                .extend(heard.moves.iter().cloned().map(|(i, m)| (i + offset, m)));
            merged.causes.extend(&heard.causes);
            merged.together.extend(&heard.together);
            events.extend(view.events.iter().cloned());
            merged.stack.clone_from(&heard.stack);
        }
        let mut view = rest[2][seat].0.clone();
        view.events = events;
        let script = screen.script(&view, &merged).to_string();
        let (before, _) = script.split_once("strike").expect("combat damage");
        assert!(before.contains("+point block #256 > #3"), "{script}");
        assert!(before.contains("+point block #258 > #0"), "{script}");
    }
}
