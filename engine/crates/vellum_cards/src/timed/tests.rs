//! The five fixtures of `tools/tests/fixtures/xmage_tests` that Vellum can play, and the cases
//! where the player's choice of action or answer matters.

use serde_json::{Value, json};

use super::{Outcome, Record, Report, play};

const FIXTURES: &str = "tools/tests/fixtures/xmage_tests";

fn fixture(name: &str) -> Value {
    let path = format!("{FIXTURES}/{name}.json");
    let text = vellum_test_files::read_to_string(path).expect("a fixture");
    serde_json::from_str(&text).expect("a fixture is JSON")
}

fn played(record: Value) -> Report {
    let record: Record = serde_json::from_value(record).expect("a record");
    play(&crate::CARDS, &record)
}

/// Agreeing also means the printed scenario replayed: the player says `unplayable` otherwise.
fn agrees(record: Value) {
    let report = played(record);
    assert_eq!(report.outcome, Outcome::Agrees, "{report:#?}");
    assert!(report.source.is_some_and(|s| s.contains(".actions(&[")));
}

/// Changes the `check`th check's value and expects both values in the report.
fn disagrees(name: &str, check: usize, wrong: &Value, found: &str) {
    let mut record = fixture(name);
    record["checks"][check]["value"] = wrong.clone();
    let report = played(record);
    assert_eq!(report.outcome, Outcome::Disagrees, "{report:#?}");
    let [failed] = &report.failed[..] else {
        panic!("one failed check: {report:#?}");
    };
    assert_eq!((failed.check, &failed.expected), (check, wrong));
    assert_eq!(failed.found, found);
}

#[test]
fn an_activated_ability() {
    agrees(fixture("activated_ability"));
    disagrees("activated_ability", 0, &json!(18), "19");
}

#[test]
fn an_attack_and_a_block() {
    agrees(fixture("attack_and_block"));
    disagrees("attack_and_block", 2, &json!(19), "20");
}

#[test]
fn a_cast_and_a_wait() {
    agrees(fixture("cast_and_wait"));
    disagrees("cast_and_wait", 0, &json!(2), "1");
}

#[test]
fn checks_in_the_middle_of_a_turn() {
    agrees(fixture("check_mid_turn"));
    disagrees("check_mid_turn", 1, &json!([6, 5]), "5/5");
}

#[test]
fn a_copy_chosen_as_it_enters() {
    agrees(fixture("clone_choice"));
    disagrees("clone_choice", 1, &json!(2), "1");
}

#[test]
fn a_test_with_unsupported_calls_is_not_played() {
    let report = played(fixture("unsupported_calls"));
    assert_eq!(report.outcome, Outcome::Unplayable);
    assert!(report.source.is_none());
}

/// A game of player A's hand against player B's board, with four untapped Forests and a
/// Mountain for A, stopping at the beginning of combat.
fn record(hand: &[&str], actions: &[Value], checks: &[Value]) -> Value {
    let mut setup = vec![
        json!({"player": "A", "zone": "battlefield", "card": "Forest", "count": 4,
               "tapped": false}),
        json!({"player": "A", "zone": "battlefield", "card": "Mountain", "count": 1,
               "tapped": false}),
        json!({"player": "A", "zone": "battlefield", "card": "Grizzly Bears", "count": 1,
               "tapped": false}),
    ];
    for card in hand {
        setup.push(
            json!({"player": "A", "zone": "hand", "card": card, "count": 1,
                          "tapped": false}),
        );
    }
    json!({"id": "cards/fixtures/made.java::test", "hash": "000000000000", "strict": true,
           "seats": 2, "setup": setup, "actions": actions,
           "stop": {"turn": 1, "step": "BeginningOfCombat"}, "checks": checks})
}

fn cast(card: &str, target: &Value) -> Value {
    json!({"player": "A", "turn": 1, "step": "PrecombatMain", "do": "cast", "card": card,
           "targets": [target]})
}

fn timed(check: &str, after: usize, mut fields: Value) -> Value {
    fields["check"] = check.into();
    fields["at"] = json!({"turn": 1, "step": "PrecombatMain"});
    fields["after"] = after.into();
    fields["player"] = "A".into();
    fields
}

#[test]
fn an_upkeep_ability_triggers_in_the_first_turn() {
    let life = [json!({"check": "life", "player": "A", "value": 19})];
    let mut record = record(&[], &[], &life);
    record["setup"].as_array_mut().expect("a setup").push(json!(
        {"player": "A", "zone": "battlefield", "card": "Phyrexian Arena", "count": 1,
         "tapped": false}));
    agrees(record);
}

#[test]
fn a_cast_offer_is_taken_after_a_may_you_answer() {
    let checks =
        [json!({"check": "graveyard_count", "player": "A", "card": "Divination", "value": 1})];
    let mut record = record(&[], &[], &checks);
    record["setup"].as_array_mut().expect("a setup").extend([
        json!({"player": "A", "zone": "battlefield", "card": "Galvanoth", "count": 1,
               "tapped": false}),
        json!({"player": "A", "zone": "library", "card": "Divination", "count": 1,
               "tapped": false}),
    ]);
    record["answers"] = json!({"A": {"choices": [true, true]}});
    agrees(record);
}

#[test]
fn a_player_can_draw_on_several_turns() {
    let mut record = record(
        &[],
        &[],
        &[json!({"check": "hand_count", "player": "A",
                                                "value": 2})],
    );
    record["stop"] = json!({"turn": 5, "step": "PrecombatMain"});
    agrees(record);
}

#[test]
fn a_stop_in_the_step_of_a_cast_comes_after_it_resolves() {
    let actions = [cast("Giant Growth", &json!("Grizzly Bears"))];
    let checks = [
        json!({"check": "graveyard_count", "player": "A", "card": "Giant Growth",
                         "value": 1}),
    ];
    let mut record = record(&["Giant Growth"], &actions, &checks);
    record["stop"] = json!({"turn": 1, "step": "PrecombatMain"});
    agrees(record);
}

#[test]
fn a_player_who_never_gets_priority_is_offered_nothing() {
    let mut check = timed("playable", 0, json!({"ability": "Cast Shock", "not": true}));
    check["player"] = "B".into();
    let mut record = record(&[], &[], &[check]);
    record["stop"] = json!({"turn": 1, "step": "End"});
    agrees(record);
}

#[test]
fn a_second_spell_is_cast_while_the_first_is_on_the_stack() {
    let actions = [
        cast("Giant Growth", &json!("Grizzly Bears")),
        cast("Lightning Bolt", &json!({"player": "B"})),
    ];
    let checks = [timed("stack_size", 2, json!({"value": 2}))];
    agrees(record(
        &["Giant Growth", "Lightning Bolt"],
        &actions,
        &checks,
    ));
}

#[test]
fn an_action_that_is_not_offered_leaves_the_next_to_be_done() {
    // A land can't be played while a spell is on the stack, but an instant can be cast.
    let actions = [
        cast("Giant Growth", &json!("Grizzly Bears")),
        json!({"player": "A", "turn": 1, "step": "PrecombatMain", "do": "play_land",
               "card": "Island"}),
        cast("Lightning Bolt", &json!({"player": "B"})),
    ];
    let checks = [timed("stack_size", 3, json!({"value": 2}))];
    let report = played(record(
        &["Giant Growth", "Island", "Lightning Bolt"],
        &actions,
        &checks,
    ));
    // The land is played once the stack is empty, so nothing is left over.
    assert_eq!(report.outcome, Outcome::Agrees, "{report:#?}");

    // One that is never offered is reported.
    let actions = [
        cast("Serra Angel", &json!("Grizzly Bears")),
        cast("Lightning Bolt", &json!({"player": "B"})),
    ];
    let report = played(record(&["Serra Angel", "Lightning Bolt"], &actions, &[]));
    assert_eq!(report.outcome, Outcome::Leftover, "{report:#?}");
    assert_eq!(report.skipped, [0]);
}

#[test]
fn a_wait_for_one_leaves_the_rest_of_the_stack() {
    let actions = [
        cast("Giant Growth", &json!("Grizzly Bears")),
        cast("Lightning Bolt", &json!({"player": "B"})),
        json!({"player": "A", "turn": 1, "step": "PrecombatMain", "do": "wait", "count": 1}),
    ];
    let checks = [
        timed("stack_size", 3, json!({"value": 1})),
        timed("life", 3, json!({"value": 20})),
    ];
    let mut record = record(&["Giant Growth", "Lightning Bolt"], &actions, &checks);
    record["checks"][1]["player"] = "A".into();
    agrees(record);
}

#[test]
fn a_decision_with_no_answer_is_never_picked() {
    // Two creatures to choose between, and the test names neither.
    let actions = [
        json!({"player": "A", "turn": 1, "step": "PrecombatMain", "do": "cast",
                          "card": "Giant Growth"}),
    ];
    let mut record = record(&["Giant Growth"], &actions, &[]);
    record["setup"].as_array_mut().expect("a list").push(json!(
        {"player": "B", "zone": "battlefield", "card": "Silvercoat Lion", "count": 1,
         "tapped": false}
    ));
    let report = played(record);
    assert_eq!(report.outcome, Outcome::Unanswered, "{report:#?}");
    assert_eq!(report.reason.as_deref(), Some("Target"));
}

#[test]
fn a_keyword_the_permanent_lacks_disagrees_and_still_replays() {
    let mut record = fixture("clone_choice");
    record["checks"][3]["value"] = "trample".into();
    let report = played(record);
    // `unplayable` would mean the printed scenario did not fail where the test does.
    assert_eq!(report.outcome, Outcome::Disagrees, "{report:#?}");
    assert_eq!(report.failed.len(), 1);
}

#[test]
fn a_count_with_no_owner_counts_every_players() {
    let checks = [
        json!({"check": "permanent_count", "card": "Grizzly Bears", "value": 2}),
        // Timed: the player only says who runs it.
        timed(
            "exile_count",
            0,
            json!({"card": "Silvercoat Lion", "value": 1}),
        ),
        // At the stop, the player is the owner.
        json!({"check": "exile_count", "player": "A", "card": "Silvercoat Lion", "value": 0}),
    ];
    let mut record = record(&[], &[], &checks);
    let setup = record["setup"].as_array_mut().expect("a list");
    for (zone, card) in [
        ("battlefield", "Grizzly Bears"),
        ("exile", "Silvercoat Lion"),
    ] {
        setup.push(
            json!({"player": "B", "zone": zone, "card": card, "count": 1,
                          "tapped": false}),
        );
    }
    agrees(record.clone());

    record["checks"][0]["value"] = 3.into();
    let report = played(record);
    assert_eq!(report.outcome, Outcome::Disagrees, "{report:#?}");
    assert_eq!(report.failed[0].found, "2");
}

#[test]
fn a_spell_is_not_cast_as_its_adventure() {
    // One Forest can't pay for the Giant, and a Forest with the Mountain could pay {1}{R}.
    let actions = [cast("Bonecrusher Giant", &json!({"player": "B"}))];
    let mut record = record(&["Bonecrusher Giant"], &actions, &[]);
    record["setup"][0]["count"] = 1.into();
    let report = played(record);
    assert_eq!(report.outcome, Outcome::Leftover, "{report:#?}");
    assert_eq!(report.skipped, [0]);
}

#[test]
fn naming_the_only_payable_way_to_cast_leaves_nothing_unused() {
    let actions = [cast("Thorn Elemental", &Value::Null)];
    let mut record = record(&["Thorn Elemental"], &actions, &[]);
    record["actions"][0]["targets"] = json!([]);
    record["setup"]
        .as_array_mut()
        .expect("the setup")
        .push(json!(
            {"player": "A", "zone": "battlefield", "card": "Ashling, the Limitless", "count": 1,
             "tapped": false}
        ));
    record["answers"] = json!({"A": {"choices": ["Cast with Evoke alternative cost: {4}"]}});
    agrees(record);
}

#[test]
fn an_optional_cost_with_no_answer_is_never_chosen() {
    let actions = [cast("Burst Lightning", &json!({"player": "B"}))];
    let report = played(record(&["Burst Lightning"], &actions, &[]));
    assert_eq!(report.outcome, Outcome::Unanswered, "{report:#?}");
}

#[test]
fn a_wait_for_one_is_one_pass_though_a_trigger_keeps_the_stack() {
    let mut visionary = cast("Elvish Visionary", &Value::Null);
    visionary["targets"] = json!([]);
    let actions = [
        visionary,
        json!({"player": "A", "turn": 1, "step": "PrecombatMain", "do": "wait", "count": 1}),
    ];
    let checks = [timed("stack_size", 2, json!({"value": 1}))];
    agrees(record(&["Elvish Visionary"], &actions, &checks));
}

#[test]
fn a_spell_is_castable_from_any_zone_that_holds_it() {
    let checks = [timed(
        "playable",
        0,
        json!({"ability": "Cast Lightning Bolt"}),
    )];
    let mut record = record(&["Lightning Bolt"], &[], &checks);
    record["setup"].as_array_mut().expect("a list").push(json!(
        {"player": "A", "zone": "graveyard", "card": "Lightning Bolt", "count": 1,
         "tapped": false}
    ));
    agrees(record);
}

#[test]
fn a_spell_is_castable_from_the_top_of_a_library() {
    let checks = [timed(
        "playable",
        0,
        json!({"ability": "Cast Elvish Visionary"}),
    )];
    let mut record = record(&[], &[], &checks);
    record["setup"].as_array_mut().expect("a list").extend([
        json!({"player": "A", "zone": "battlefield", "card": "Vivien, Monsters' Advocate",
               "count": 1, "tapped": false}),
        json!({"player": "A", "zone": "library", "card": "Elvish Visionary", "count": 1,
               "tapped": false}),
    ]);
    agrees(record);
}

/// Verrak reads the life paid to activate, which only the `Large` layout records.
#[test]
fn a_game_the_small_layout_cannot_hold_is_played_in_the_large_one() {
    let activate = json!({"player": "A", "turn": 1, "step": "PrecombatMain", "do": "activate",
                          "ability": "{B/P}:"});
    let checks = [json!({"check": "life", "player": "A", "value": 16})];
    let mut record = record(&[], &[activate], &checks);
    record["setup"] = ["Verrak, Warped Sengir", "Pestilent Souleater"]
        .map(|card| {
            json!({"player": "A", "zone": "battlefield", "card": card, "count": 1,
                   "tapped": false})
        })
        .into_iter()
        .collect();
    record["answers"] = json!({"A": {"choices": [true]}});
    agrees(record);
}

/// Elvish Visionary's {1}{G} can be paid with two Forests or with one and Mana Crypt, and each
/// check holds for only one of the two.
#[test]
fn a_test_that_only_one_payment_satisfies_agrees_and_says_so() {
    let dependent = [true, false].map(|unused| {
        let mut visionary = cast("Elvish Visionary", &Value::Null);
        visionary["targets"] = json!([]);
        let checks =
            [json!({"check": "tapped", "player": "A", "card": "Mana Crypt", "not": unused})];
        let mut record = record(&["Elvish Visionary"], &[visionary], &checks);
        record["setup"][0]["count"] = 2.into();
        // Mana Crypt in the Mountain's place.
        record["setup"][1]["card"] = "Mana Crypt".into();
        let report = played(record);
        assert_eq!(report.outcome, Outcome::Agrees, "{report:#?}");
        report.payment_dependent
    });
    assert_eq!(dependent.iter().filter(|&&d| d).count(), 1, "{dependent:?}");
}

/// Lightning Bolt takes B to 17, and Giant Growth stays in hand.
#[test]
fn only_a_card_that_changes_the_result_is_load_bearing() {
    let actions = [cast("Lightning Bolt", &json!({"player": "B"}))];
    let checks = [json!({"check": "life", "player": "B", "value": 17})];
    let report = played(record(
        &["Lightning Bolt", "Giant Growth"],
        &actions,
        &checks,
    ));
    assert_eq!(report.outcome, Outcome::Agrees, "{report:#?}");
    assert_eq!(report.load_bearing, ["Lightning Bolt"], "{report:#?}");
    assert!(!report.new_pair);
}

#[test]
fn a_dual_land_that_pays_for_a_spell_is_not_load_bearing() {
    let mut made = record(
        &["Lightning Bolt"],
        &[cast("Lightning Bolt", &json!({"player": "B"}))],
        &[json!({"check": "life", "player": "B", "value": 17})],
    );
    made["setup"][1]["card"] = "Taiga".into();
    let report = played(made);
    assert_eq!(report.outcome, Outcome::Agrees, "{report:#?}");
    assert_eq!(report.load_bearing, ["Lightning Bolt"], "{report:#?}");
}

/// A library scenario has Giant Growth and Lightning Bolt together, and none has Lightning Bolt
/// with Might of Old Krosa.
#[test]
fn a_pair_of_load_bearing_cards_is_new_when_no_scenario_names_both() {
    for (second, new) in [("Giant Growth", false), ("Might of Old Krosa", true)] {
        let actions = [
            cast(second, &json!("Grizzly Bears")),
            cast("Lightning Bolt", &json!({"player": "B"})),
        ];
        let checks = [timed("stack_size", 2, json!({"value": 2}))];
        let report = played(record(&[second, "Lightning Bolt"], &actions, &checks));
        assert_eq!(report.outcome, Outcome::Agrees, "{report:#?}");
        let mut expected = [second, "Lightning Bolt"];
        expected.sort_unstable();
        assert_eq!(report.load_bearing, expected, "{report:#?}");
        assert_eq!(report.new_pair, new, "{report:#?}");
    }
}

#[test]
fn saying_that_a_copy_gets_new_targets_leaves_nothing_unused() {
    let actions = [cast("Lightning Bolt", &json!({"player": "B"}))];
    let checks = [
        json!({"check": "life", "player": "A", "value": 17}),
        json!({"check": "life", "player": "B", "value": 17}),
    ];
    let mut record = record(&["Lightning Bolt"], &actions, &checks);
    record["setup"]
        .as_array_mut()
        .expect("the setup")
        .push(json!(
            {"player": "A", "zone": "battlefield", "card": "Hive Mind", "count": 1, "tapped": false}
        ));
    record["answers"] = json!({"B": {"choices": [true], "targets": [{"player": "A"}]}});
    agrees(record);
}

#[test]
fn a_tapped_count_counts_the_tapped_or_the_untapped() {
    let actions = [cast("Giant Growth", &json!("Grizzly Bears"))];
    let forests = |value: u8, not: bool| json!({"check": "tapped", "card": "Forest", "value": value, "not": not});
    let record = |checks: &[Value]| record(&["Giant Growth"], &actions, checks);
    agrees(record(&[forests(1, false), forests(3, true)]));
    for wrong in [forests(2, false), forests(1, true)] {
        let report = played(record(&[wrong]));
        assert_eq!(report.outcome, Outcome::Disagrees, "{report:#?}");
    }
}

#[test]
fn an_attachment_is_checked_against_the_controller_of_its_host() {
    // A's Aura on B's creature.
    let mut record = record(
        &["Pacifism"],
        &[cast("Pacifism", &json!("Silvercoat Lion"))],
        &[
            json!({"check": "attached_to", "player": "B", "card": "Pacifism",
                 "value": "Silvercoat Lion"}),
        ],
    );
    record["setup"].as_array_mut().unwrap().extend([
        json!({"player": "A", "zone": "battlefield", "card": "Plains", "count": 2,
               "tapped": false}),
        json!({"player": "B", "zone": "battlefield", "card": "Silvercoat Lion", "count": 1,
               "tapped": false}),
    ]);
    agrees(record.clone());
    record["checks"][0]["player"] = "A".into();
    let report = played(record);
    assert_eq!(report.outcome, Outcome::Disagrees, "{report:#?}");
}

#[test]
fn a_commander_game_of_four_deals_commanders_and_attacks_any_seat() {
    let setup = |player: &str, zone: &str, card: &str, count: u8| {
        json!({"player": player, "zone": zone, "card": card, "count": count,
               "tapped": false})
    };
    let life = |player: &str, value: u8| json!({"check": "life", "player": player, "value": value});
    agrees(json!({
        "id": "commander/fixtures/made.java::test", "hash": "000000000000", "strict": true,
        "seats": 4, "commander": true,
        "life": {"A": 20, "B": 20, "C": 20, "D": 20},
        "setup": [
            setup("A", "command", "Grizzly Bears", 1),
            setup("A", "battlefield", "Forest", 2),
        ],
        "actions": [{"player": "A", "turn": 1, "step": "PrecombatMain", "do": "cast",
                     "card": "Grizzly Bears"}],
        "attacks": [{"player": "A", "turn": 5, "card": "Grizzly Bears",
                     "defender": {"player": "C"}}],
        "stop": {"turn": 5, "step": "PostcombatMain"},
        "checks": [life("C", 18), life("B", 20), life("D", 20)],
    }));
}

#[test]
fn emptying_one_players_library_leaves_the_others() {
    // P1 draws their one card on turn 2, and P0 still has cards to draw on turn 3.
    let mut record = record(
        &[],
        &[],
        &[json!({"check": "hand_count", "player": "A", "value": 1})],
    );
    record["keep_library"] = json!(["B"]);
    record["setup"].as_array_mut().expect("a setup").push(
        json!({"player": "B", "zone": "library", "card": "Island", "count": 1,
                     "tapped": false}),
    );
    record["stop"] = json!({"turn": 3, "step": "PrecombatMain"});
    agrees(record);
}

#[test]
fn another_players_card_that_may_be_cast_is_playable() {
    let mut check = timed("playable", 0, json!({"ability": "Cast Bear Cub"}));
    check["at"] = json!({"turn": 1, "step": "PostcombatMain"});
    let mut record = record(&[], &[], &[check]);
    record["setup"] = json!([
        {"player": "A", "zone": "battlefield", "card": "Coram, the Undertaker", "count": 1,
         "tapped": false},
        {"player": "A", "zone": "battlefield", "card": "Forest", "count": 4, "tapped": false},
        {"player": "B", "zone": "library", "card": "Bear Cub", "count": 1, "tapped": false},
    ]);
    record["attacks"] = json!([{"player": "A", "turn": 1, "card": "Coram, the Undertaker",
                               "defender": {"player": "B"}}]);
    record["stop"] = json!({"turn": 1, "step": "End"});
    agrees(record);
}

#[test]
fn a_divided_target_is_one_target_whatever_its_amount() {
    let mut made = record(
        &["Court of Garenbrig"],
        &[
            json!({"player": "A", "turn": 1, "step": "PrecombatMain", "do": "cast",
                 "card": "Court of Garenbrig"}),
        ],
        &[json!({"check": "counter_count", "card": "Grizzly Bears",
                   "counter": "+1/+1", "value": 4})],
    );
    made["answers"] = json!({"A": {"targets": [["Grizzly Bears", {"x": 2}]]}});
    made["setup"].as_array_mut().expect("a setup").push(json!(
        {"player": "A", "zone": "battlefield", "card": "Goblin Piker", "count": 1,
         "tapped": false}
    ));
    made["stop"] = json!({"turn": 3, "step": "Draw"});
    agrees(made);
}

#[test]
fn a_card_that_may_be_cast_from_the_top_of_a_library_is_playable() {
    let mut check = timed("playable", 0, json!({"ability": "Cast Goblin Lackey"}));
    let played_with = |check: &Value| {
        let mut record = record(&[], &[], std::slice::from_ref(check));
        record["setup"].as_array_mut().expect("a list").extend([
            json!({"player": "A", "zone": "battlefield", "card": "Conspicuous Snoop", "count": 1,
                   "tapped": false}),
            json!({"player": "A", "zone": "library", "card": "Goblin Lackey", "count": 1,
                   "tapped": false}),
        ]);
        record
    };
    agrees(played_with(&check));
    check["not"] = true.into();
    assert_eq!(played(played_with(&check)).outcome, Outcome::Disagrees);
}

#[test]
fn another_players_exiled_card_that_may_be_cast_is_playable() {
    let mut check = timed("playable", 2, json!({"ability": "Cast Bear Cub"}));
    let siphon = cast("Siphon Insight", &json!({"player": "B"}));
    let wait = json!({"player": "A", "turn": 1, "step": "PrecombatMain", "do": "wait", "count": 1});
    let actions = [siphon, wait];
    let played_with = |check: &Value| {
        let mut record = record(&["Siphon Insight"], &actions, std::slice::from_ref(check));
        record["setup"].as_array_mut().expect("a list").extend([
            json!({"player": "A", "zone": "battlefield", "card": "Island", "count": 1,
               "tapped": false}),
            json!({"player": "A", "zone": "battlefield", "card": "Swamp", "count": 1,
               "tapped": false}),
            json!({"player": "B", "zone": "library", "card": "Bear Cub", "count": 2,
                   "tapped": false}),
        ]);
        record
    };
    agrees(played_with(&check));
    check["not"] = true.into();
    assert_eq!(played(played_with(&check)).outcome, Outcome::Disagrees);
}
