//! What players hold outside the table's zones as both seats see it in their scripts:
//! designations that move between players, such as the monarch, and each player's speed.

use common::scripts;
use vellum_cards::names;
use vellum_cards::props::Prop;
use vellum_scenario::prelude::{
    DecisionKind, ME, P0, P1, Resolve, Scenario, THEM, TurnStep, advance_to, stack,
};

use vellum_session::protocol::StackItem;
use vellum_session::script::Act;

use crate::common;

/// The first player casts Palace Jailer, exiles the second player's creature and becomes the
/// monarch. The second player's flier then deals them combat damage, which makes the second
/// player the monarch and so returns the exiled creature.
const MONARCH_TAKEN_IN_COMBAT: &Scenario =
    &Scenario::new("A creature that deals combat damage to the monarch takes the monarch")
        .hand(P0, &[names::PALACE_JAILER])
        .battlefield(P0, &[names::PLAINS; 4])
        .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
        .library(P0, &[names::PLAINS; 4])
        .library(P1, &[names::PLAINS; 4])
        .actions(&[
            ME.casts(names::PALACE_JAILER),
            Resolve,
            ME.chooses(DecisionKind::TriggerOrder, names::PALACE_JAILER),
            ME.targets(Prop::Vanilla),
            Resolve,
            Resolve,
            THEM.controls(Prop::Vanilla, 0),
            advance_to(1, TurnStep::End),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(Prop::Flier),
            advance_to(2, TurnStep::EndOfCombat),
            stack(0),
            THEM.controls(Prop::Vanilla, 1),
        ]);

/// Arena moves the monarch's badge to its new holder as the ability that makes them the monarch
/// resolves, before anything after it happens (`gIhJjyoJ0_M` 38:23.95). So a script sets both
/// players' designations while the monarch's combat-damage trigger resolves, before Palace
/// Jailer's trigger that returns the exiled creature goes on the stack.
#[test]
fn the_monarch_moves_while_the_trigger_that_moves_it_resolves() {
    let scripts = scripts(MONARCH_TAKEN_IN_COMBAT);
    let (n, [first, second]) = (scripts.iter().enumerate())
        .find(|(_, [first, _])| {
            (first.lines()).any(|line| line.starts_with("strike ") && line.contains(" > you "))
        })
        .expect("a script in which the flier deals the first player combat damage");
    for (seat, script, monarch) in [
        ("first", first, "set opponent designations monarch"),
        ("second", second, "set you designations monarch"),
    ] {
        let lines: Vec<&str> = script.lines().collect();
        let at = |wanted: &dyn Fn(&str) -> bool, what: &str| {
            (lines.iter().position(|line| wanted(line)))
                .unwrap_or_else(|| panic!("script {n}, {seat} seat, has {what}:\n{script}"))
        };
        let emerges = at(
            &|line| line.starts_with("emerge ") && line.contains("(The Monarch, triggered)"),
            "the monarch's trigger",
        );
        let moves = at(&|line| line.contains(monarch), monarch);
        let returns = at(
            &|line| line.starts_with("emerge ") && line.contains("(Palace Jailer, triggered)"),
            "the Jailer's return trigger",
        );
        assert!(
            emerges < moves && moves < returns,
            "script {n}, {seat} seat, moves the monarch as its trigger resolves:\n{script}"
        );
    }
}

/// The first player's creature deals the second player combat damage, and the first player's
/// speed goes from 2 to 3.
const SPEED_RAISED_IN_COMBAT: &Scenario =
    &Scenario::new("Combat damage to an opponent raises the attacker's speed")
        .battlefield(P0, &[names::WALKING_SARCOPHAGUS])
        .speed(P0, 2)
        .library(P0, &[names::PLAINS; 4])
        .library(P1, &[names::PLAINS; 4])
        .actions(&[
            ME.attacks_with(names::WALKING_SARCOPHAGUS),
            advance_to(1, TurnStep::PostcombatMain),
            ME.speed(3),
        ]);

/// Arena puts the rise of a speed on the stack as a card of its own, "Start Your Engines!", with
/// a line to the player's speed, and changes the number as it resolves (`4KQXE9AfCUs` 24:38 to
/// 24:40.5).
#[test]
fn a_speed_changes_while_the_ability_that_raises_it_resolves() {
    let scripts = scripts(SPEED_RAISED_IN_COMBAT);
    for (at, (seat, whose)) in [("first", "you"), ("second", "opponent")]
        .into_iter()
        .enumerate()
    {
        let lines: Vec<&str> = (scripts.iter())
            .flat_map(|seats| seats[at].lines())
            .collect();
        let all = lines.join("\n");
        let place = |what: &str, wanted: &dyn Fn(&str) -> bool| {
            (lines.iter().position(|line| wanted(line)))
                .unwrap_or_else(|| panic!("the {seat} seat has {what}:\n{all}"))
        };
        let emerges = place("the trigger", &|line| {
            line.starts_with("emerge ") && line.contains("Speed, triggered")
        });
        let points = place("its line to the speed", &|line| {
            line.contains("+point source a") && line.contains(whose)
        });
        let changes = place("the new speed", &|line| {
            line.contains(&format!("set {whose} speed 3"))
        });
        let leaves = place("the trigger's departure", &|line| {
            line.starts_with("vanish a")
        });
        assert!(
            emerges < points && points < changes && changes < leaves,
            "{seat} seat:\n{all}"
        );
    }
}

/// The card on the stack shows the speed the ability raises its controller's to, 3 from 2,
/// though it goes on the stack and resolves within one update, whose view already has speed 3.
#[test]
fn the_ability_that_raises_a_speed_says_the_new_speed() {
    let raised: Vec<Option<u8>> = common::views(SPEED_RAISED_IN_COMBAT, |_, _, _| {})
        .into_iter()
        .flat_map(|[first, _]| first.script.expect("a view's script").beats)
        .flatten()
        .filter_map(|step| match step.act {
            Act::Emerge {
                item: StackItem::Ability { speed, .. },
                ..
            } => Some(speed),
            _ => None,
        })
        .collect();
    assert_eq!(raised, [Some(3)]);
}
