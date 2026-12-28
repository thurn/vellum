//! What players hold outside the table's zones as both seats see it in their scripts:
//! designations that move between players, such as the monarch, and each player's speed.

use common::scripts;
use vellum_card::CounterKind;
use vellum_cards::names;
use vellum_cards::props::Prop;
use vellum_scenario::Counters;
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

/// Earthbend names the land face that left, even though the front face returns.
/// Stealing the creature that earthbent it does not change who controls the return.
#[test]
fn the_return_shows_the_land_face_and_the_original_controller() {
    use names::{
        BADGERMOLE_CUB, CONTROL_MAGIC, FOREST, ISLAND, PLAINS, SWAMP, TREASURE_COVE, TREASURE_MAP,
        UNMAKE,
    };
    use vellum_scenario::Permanent;
    use vellum_session::protocol::Side;

    const SCENE: Scenario =
        Scenario::new("Control Magic takes the Cub before Treasure Cove leaves")
            .hand(P0, &[BADGERMOLE_CUB])
            .battlefield(P0, &[FOREST, SWAMP])
            .permanents(P0, &[Permanent::new(TREASURE_MAP).transformed().tapped()])
            .hand(P1, &[CONTROL_MAGIC])
            .library(P1, &[UNMAKE, ISLAND])
            .battlefield(
                P1,
                &[ISLAND, ISLAND, ISLAND, ISLAND, PLAINS, PLAINS, PLAINS],
            )
            .actions(&[
                ME.casts(BADGERMOLE_CUB),
                Resolve,
                ME.targets(TREASURE_COVE),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(CONTROL_MAGIC),
                THEM.targets(BADGERMOLE_CUB),
                Resolve,
                THEM.controls(BADGERMOLE_CUB, 1),
                THEM.casts(UNMAKE),
                THEM.targets(TREASURE_COVE),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                ME.tapped(TREASURE_MAP, 1),
            ]);
    let views = common::views(&SCENE, |_, _, _| {});
    for (seat, expected) in [(0, Side::YOU), (1, Side::OPPONENT)] {
        let mut steps = views
            .iter()
            .flat_map(|pair| &pair[seat].script)
            .flat_map(|s| s.beats.iter().flatten());
        assert!(steps.any(|step| {
            matches!(
                &step.act,
                Act::Emerge {
                    item: StackItem::Ability { name, title: Some(title), controller, .. },
                    ..
                } if name == TREASURE_COVE && title == "Earthbend" && *controller == expected
            )
        }));
    }
}

/// The active player has two rad counters, and their main phase begins.
const RADIATION: &Scenario = &Scenario::new("radiation")
    .at(3, P0, TurnStep::Upkeep)
    .hand(P0, &[names::CONTAMINATED_DRINK])
    // With these the instant can be cast in upkeep, so a view precedes the main phase.
    .battlefield(P0, &[names::ISLAND, names::SWAMP])
    .player_counters(
        P0,
        &[Counters {
            kind: CounterKind::Rad,
            count: 2,
        }],
    )
    .library(
        P0,
        &[names::PLAINS, names::CONTAMINATED_DRINK, names::PLAINS],
    )
    .actions(&[
        advance_to(3, TurnStep::PrecombatMain),
        Resolve,
        ME.player_counters(CounterKind::Rad, 1),
    ]);

/// The ability of rad counters stands on the stack as "Radiation", with no source to point from,
/// and says what it does, which no card of the game prints.
#[test]
fn radiation_stands_on_the_stack_under_its_own_name() {
    let mut shown: Vec<_> = common::views(RADIATION, |_, _, _| {})
        .into_iter()
        .flatten()
        .flat_map(|view| view.script.expect("a view's script").beats)
        .flatten()
        .filter_map(|step| match step.act {
            Act::Emerge {
                item:
                    StackItem::Ability {
                        source,
                        title,
                        text,
                        ..
                    },
                ..
            } => Some((
                source.is_some(),
                title,
                text.is_some_and(|t| t.contains("mill")),
            )),
            _ => None,
        })
        .collect();
    shown.dedup();
    assert_eq!(shown, [(false, Some("Radiation".to_owned()), true)]);
}
