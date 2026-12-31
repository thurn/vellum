//! Tests for `vellum_kernel::edit` via `Game::edit`, replay round-trips (`Entry::Edit`,
//! `Entry::Reseed`, `Entry::ChanceReset`, `ReplayFile::edited`), invariant rejection of illegal
//! zone moves, and loading a previous-format (v18) save.

#[path = "edits/setup.rs"]
mod setup;

use vellum_cards::CARDS;
use vellum_engine::edit::{Edit, EditError};
use vellum_engine::ids::SlotId as _;
use vellum_engine::state::{CounterKind, Pending, TurnStep, Zone, ZoneKey};
use vellum_engine::zone::Place;
use vellum_engine::{LargeCardIx, LargeSlot, Seat};
use vellum_session::replay::{Entry, FORMAT_VERSION, ReplayFile};
use vellum_session::{
    CandidateIndex, Format, Game, SessionId, StartGame, Status, StopsSetting, migrate,
};

const SESSION: SessionId = SessionId(1);

fn start_two_player_game(seed: u64) -> Game {
    let deck = vec![
        (20, "Mountain".to_owned()),
        (20, "Forest".to_owned()),
        (10, "Grizzly Bears".to_owned()),
        (10, "Lightning Bolt".to_owned()),
    ];
    let start = StartGame {
        seed,
        format: Format::CONSTRUCTED,
        decks: vec![deck.clone(), deck],
        humans: vec![Seat::P0],
        agents: StartGame::others(2, &[Seat::P0], "random"),
        stops: StopsSetting::EXACT,
        sideboards: Vec::new(),
        ante: false,
        supplements: Vec::new(),
    };
    Game::new(&CARDS, &start, SESSION).expect("valid two-player game")
}

/// Plays to the first human priority decision in P0's precombat main phase (keeping opening hands).
fn to_human_main_phase(game: &mut Game) {
    for _ in 0..500 {
        while game.next_view().is_some() {}
        if let Some(open) = game.open() {
            let state = game.state();
            if state.turn().step() == TurnStep::PrecombatMain
                && state.turn().active() == Seat::P0
                && state.turn().priority() == Seat::P0
            {
                return;
            }
            // Keep opening hand / pass priority to reach P0's first main phase.
            let answer = open
                .answer(open.id(), CandidateIndex(0))
                .expect("first candidate exists");
            game.choose(answer);
        } else {
            panic!("game ended before P0's precombat main phase");
        }
    }
    panic!("did not reach P0's precombat main phase");
}

fn to_large_slot(slot: vellum_engine::Slot) -> LargeSlot {
    slot.to().expect("Small slot fits in LargeSlot")
}

/// Serializes `game.replay()` to JSON, loads it back through `migrate::to_current`, replays it in
/// a fresh `Game`, and asserts that the boards match identically.
fn save_and_replay(game: &Game) -> Game {
    let bytes = game.replay().to_bytes().expect("replay serializes");
    let value: serde_json::Value = serde_json::from_slice(&bytes).expect("valid json");
    let loaded = migrate::to_current(value, &CARDS).expect("current format loads");
    assert_eq!(loaded.format_version, FORMAT_VERSION);
    assert_eq!(loaded.edited, game.replay().edited);
    let (replayed, _) =
        Game::replay_exactly(&CARDS, &loaded, SESSION).expect("edited game replays cleanly");
    assert_eq!(
        replayed.state_hash(),
        game.state_hash(),
        "replayed board must match edited board"
    );
    replayed
}

fn first_hand_slot(game: &Game, player: Seat) -> LargeSlot {
    let slot = game
        .state()
        .zone(ZoneKey::Of(player, Zone::Hand))
        .sorted(|s| (game.state().definition_name(game.table(), s), s.index(), s))
        .first()
        .map(|&(_, _, s)| s)
        .expect("player has a card in hand");
    to_large_slot(slot)
}

fn first_hand_named(game: &Game, player: Seat, name: &str) -> Option<LargeSlot> {
    game.state()
        .zone(ZoneKey::Of(player, Zone::Hand))
        .sorted(|s| (game.state().definition_name(game.table(), s), s.index(), s))
        .into_iter()
        .find(|&(n, _, _)| n == name)
        .map(|(_, _, s)| to_large_slot(s))
}

#[test]
fn edit_move_round_trips() {
    let mut game = start_two_player_game(1);
    to_human_main_phase(&mut game);

    // Move a card from P0's hand to the battlefield.
    let card = first_hand_slot(&game, Seat::P0);
    game.edit(
        Edit::Move {
            object: card,
            zone: Zone::Battlefield,
            position: None,
        },
        false,
    )
    .expect("move hand -> battlefield succeeds");
    assert!(game.replay().edited);
    assert_eq!(game.state().battlefield().len(), 1);

    // Move the top card of P0's library to the bottom of P0's library.
    let top_lib = to_large_slot(*game.state().library(Seat::P0).last().expect("library card"));
    game.edit(
        Edit::Move {
            object: top_lib,
            zone: Zone::Library,
            position: Some(Place::Bottom),
        },
        false,
    )
    .expect("move library top -> bottom succeeds");

    // Move the battlefield card to the graveyard.
    let perm = to_large_slot(game.state().battlefield()[0]);
    game.edit(
        Edit::Move {
            object: perm,
            zone: Zone::Graveyard,
            position: None,
        },
        false,
    )
    .expect("move battlefield -> graveyard succeeds");
    assert!(game.state().battlefield().is_empty());
    assert_eq!(game.state().graveyard(Seat::P0).len(), 1);

    let replayed = save_and_replay(&game);
    assert!(replayed.state().battlefield().is_empty());
    assert_eq!(replayed.state().graveyard(Seat::P0).len(), 1);
}

#[test]
fn edit_remove_stack_entry_round_trips() {
    let mut game = start_two_player_game(2);
    to_human_main_phase(&mut game);

    // Put a Mountain on the battlefield (untapped) and ensure P0 has a real Lightning Bolt in hand
    // so P0 can cast Lightning Bolt onto the stack.
    let mountain_ix: LargeCardIx = game
        .table()
        .index_named("Mountain")
        .expect("Mountain in table");
    game.edit(
        Edit::Create {
            card: mountain_ix,
            zone: Zone::Battlefield,
            owner: Seat::P0,
        },
        false,
    )
    .expect("create Mountain");
    if first_hand_named(&game, Seat::P0, "Lightning Bolt").is_none() {
        let bolt_in_lib = game
            .state()
            .library(Seat::P0)
            .iter()
            .copied()
            .find(|&s| game.state().definition_name(game.table(), s) == "Lightning Bolt")
            .expect("Lightning Bolt in library");
        game.edit(
            Edit::Move {
                object: to_large_slot(bolt_in_lib),
                zone: Zone::Hand,
                position: None,
            },
            false,
        )
        .expect("move Lightning Bolt to hand");
    }

    // Cast Lightning Bolt (pick the candidate that casts Lightning Bolt, then answer target/mana).
    let mut cast_started = false;
    for _ in 0..20 {
        while game.next_view().is_some() {}
        if !game.state().stack().is_empty()
            && matches!(game.state().pending(), Pending::None)
            && game.open().is_some()
        {
            break;
        }
        let open = game.open().expect("human decision open");
        let view = game.view_for(Seat::P0);
        let Status::Deciding { decision: d } = view.status else {
            panic!("expected human deciding status");
        };
        let idx = if cast_started {
            0
        } else {
            cast_started = true;
            d.candidates
                .iter()
                .position(|c| format!("{:?}", c.label).contains("Lightning Bolt"))
                .expect("Lightning Bolt castable")
        };
        let answer = open
            .answer(open.id(), CandidateIndex(idx as u16))
            .expect("valid candidate");
        game.choose(answer);
    }
    assert_eq!(
        game.state().stack().len(),
        1,
        "Lightning Bolt should be on the stack"
    );

    game.edit(Edit::RemoveStackEntry { index: 0 }, false)
        .expect("remove stack entry succeeds");
    assert!(game.state().stack().is_empty());

    let replayed = save_and_replay(&game);
    assert!(replayed.state().stack().is_empty());
}

#[test]
fn edit_set_life_round_trips() {
    let mut game = start_two_player_game(3);
    to_human_main_phase(&mut game);

    game.edit(
        Edit::SetLife {
            player: Seat::P1,
            life: 7,
        },
        false,
    )
    .expect("set life to 7");
    assert_eq!(game.state().player(Seat::P1).life(), 7);
    let replayed = save_and_replay(&game);
    assert_eq!(replayed.state().player(Seat::P1).life(), 7);

    // With rules enabled, setting life to 0 ends the game via state-based actions.
    game.edit(
        Edit::SetLife {
            player: Seat::P1,
            life: 0,
        },
        true,
    )
    .expect("set life to 0 with rules ends game");
    assert!(game.state().outcome().is_some());
    let replayed_end = save_and_replay(&game);
    assert_eq!(replayed_end.state().outcome(), game.state().outcome());
}

#[test]
fn edit_set_counters_round_trips() {
    let mut game = start_two_player_game(4);
    to_human_main_phase(&mut game);

    let bears_ix: LargeCardIx = game
        .table()
        .index_named("Grizzly Bears")
        .expect("Grizzly Bears in table");
    game.edit(
        Edit::Create {
            card: bears_ix,
            zone: Zone::Battlefield,
            owner: Seat::P0,
        },
        false,
    )
    .expect("create Grizzly Bears");
    let plus_one = CounterKind::named("+1/+1").expect("+1/+1 counter kind");
    let perm = to_large_slot(game.state().battlefield()[0]);
    game.edit(
        Edit::SetCounters {
            object: perm,
            kind: plus_one,
            count: 3,
        },
        false,
    )
    .expect("set +1/+1 counters");
    assert_eq!(
        game.state()
            .counters_of(game.state().battlefield()[0], plus_one),
        3
    );

    let replayed = save_and_replay(&game);
    assert_eq!(
        replayed
            .state()
            .counters_of(replayed.state().battlefield()[0], plus_one),
        3
    );
}

#[test]
fn edit_set_tapped_round_trips() {
    let mut game = start_two_player_game(5);
    to_human_main_phase(&mut game);

    let card = first_hand_slot(&game, Seat::P0);
    game.edit(
        Edit::Move {
            object: card,
            zone: Zone::Battlefield,
            position: None,
        },
        false,
    )
    .expect("move to battlefield");
    let perm = to_large_slot(game.state().battlefield()[0]);
    game.edit(
        Edit::SetTapped {
            object: perm,
            tapped: true,
        },
        false,
    )
    .expect("set tapped");
    assert!(
        game.state()
            .object(game.state().battlefield()[0])
            .is_tapped()
    );

    let replayed = save_and_replay(&game);
    assert!(
        replayed
            .state()
            .object(replayed.state().battlefield()[0])
            .is_tapped()
    );
}

#[test]
fn edit_set_controller_round_trips() {
    let mut game = start_two_player_game(6);
    to_human_main_phase(&mut game);

    let bears_ix: LargeCardIx = game
        .table()
        .index_named("Grizzly Bears")
        .expect("Grizzly Bears in table");
    game.edit(
        Edit::Create {
            card: bears_ix,
            zone: Zone::Battlefield,
            owner: Seat::P0,
        },
        false,
    )
    .expect("create Grizzly Bears");
    let perm = to_large_slot(game.state().battlefield()[0]);
    game.edit(
        Edit::SetController {
            object: perm,
            controller: Seat::P1,
        },
        false,
    )
    .expect("set controller to P1");
    assert_eq!(
        game.state().controller(game.state().battlefield()[0]),
        Seat::P1
    );

    let replayed = save_and_replay(&game);
    assert_eq!(
        replayed
            .state()
            .controller(replayed.state().battlefield()[0]),
        Seat::P1
    );
}

#[test]
fn edit_create_round_trips() {
    let mut game = start_two_player_game(7);
    to_human_main_phase(&mut game);

    let bears_ix: LargeCardIx = game
        .table()
        .index_named("Grizzly Bears")
        .expect("Grizzly Bears in table");
    game.edit(
        Edit::Create {
            card: bears_ix,
            zone: Zone::Battlefield,
            owner: Seat::P0,
        },
        false,
    )
    .expect("create on battlefield");
    assert_eq!(game.state().battlefield().len(), 1);
    assert_eq!(
        game.state()
            .definition_name(game.table(), game.state().battlefield()[0]),
        "Grizzly Bears"
    );

    let replayed = save_and_replay(&game);
    assert_eq!(replayed.state().battlefield().len(), 1);
    assert_eq!(
        replayed
            .state()
            .definition_name(replayed.table(), replayed.state().battlefield()[0]),
        "Grizzly Bears"
    );
}

#[test]
fn edit_end_turn_round_trips() {
    let mut game = start_two_player_game(8);
    to_human_main_phase(&mut game);

    let turn_before = game.state().turn().number();
    game.edit(Edit::EndTurn, false)
        .expect("end turn without rules moves to cleanup");
    assert_eq!(game.state().turn().number(), turn_before);
    assert_eq!(game.state().turn().step(), TurnStep::Cleanup);
    assert!(game.state().stack().is_empty());

    let replayed = save_and_replay(&game);
    assert_eq!(replayed.state().turn().number(), turn_before);
    assert_eq!(replayed.state().turn().step(), TurnStep::Cleanup);
}

#[test]
fn invariants_reject_move_to_illegal_zones() {
    let mut game = start_two_player_game(9);
    to_human_main_phase(&mut game);

    let hash_before = game.state_hash();
    let card = first_hand_slot(&game, Seat::P0);

    for illegal in [Zone::Nowhere, Zone::Merged, Zone::Stack] {
        let err = game
            .edit(
                Edit::Move {
                    object: card,
                    zone: illegal,
                    position: None,
                },
                false,
            )
            .expect_err("move to illegal zone must be rejected by invariants");
        assert!(
            matches!(err, EditError::Invariant(_)),
            "expected EditError::Invariant for {illegal:?}, got {err:?}"
        );
        assert_eq!(
            game.state_hash(),
            hash_before,
            "failed edit to {illegal:?} must leave state unchanged"
        );
        assert!(
            !game.replay().edited,
            "failed edit must not mark replay as edited"
        );
    }
}

#[test]
fn reseed_and_chance_reset_replay() {
    let mut game = start_two_player_game(10);
    to_human_main_phase(&mut game);

    let mut file: ReplayFile = game.replay().clone();
    file.log.push(Entry::Reseed { seat: 1, seed: 42 });
    file.log.push(Entry::ChanceReset { seed: 99 });
    file.edited = true;

    let bytes = file.to_bytes().expect("serializes");
    let value: serde_json::Value = serde_json::from_slice(&bytes).expect("valid json");
    let loaded = migrate::to_current(value, &CARDS).expect("loads");
    let (replayed, _) =
        Game::replay_exactly(&CARDS, &loaded, SESSION).expect("replays reseed and chance reset");
    assert!(replayed.replay().edited);
    assert!(
        replayed
            .replay()
            .log
            .contains(&Entry::Reseed { seat: 1, seed: 42 })
    );
    assert!(
        replayed
            .replay()
            .log
            .contains(&Entry::ChanceReset { seed: 99 })
    );

    // Earlier v19 saves wrote unit `"chanceReset"` without a seed; they must still load and replay.
    let mut legacy_value: serde_json::Value = serde_json::from_slice(&bytes).expect("valid json");
    let log = legacy_value["log"].as_array_mut().expect("log array");
    *log.last_mut().expect("last entry") = serde_json::json!("chanceReset");
    let legacy_loaded = migrate::to_current(legacy_value, &CARDS).expect("loads legacy v19");
    let (legacy_replayed, _) =
        Game::replay_exactly(&CARDS, &legacy_loaded, SESSION).expect("replays legacy chance reset");
    assert!(
        legacy_replayed
            .replay()
            .log
            .contains(&Entry::ChanceReset { seed: 0 })
    );
}

#[test]
fn previous_format_v18_save_loads_and_replays() {
    let mut game = start_two_player_game(11);
    to_human_main_phase(&mut game);

    let bytes = game.replay().to_bytes().expect("serializes");
    let mut value: serde_json::Value = serde_json::from_slice(&bytes).expect("valid json");
    value["formatVersion"] = serde_json::json!(18);
    value.as_object_mut().unwrap().remove("edited");

    let loaded = migrate::to_current(value, &CARDS).expect("v18 save migrates to v19");
    assert_eq!(loaded.format_version, FORMAT_VERSION);
    assert!(!loaded.edited);

    let (replayed, _) = Game::replay_exactly(&CARDS, &loaded, SESSION).expect("v18 save replays");
    assert_eq!(replayed.state_hash(), game.state_hash());
}

fn start_shared_deck_game(seed: u64) -> Game {
    let deck = vec![
        (20, "Mountain".to_owned()),
        (20, "Forest".to_owned()),
        (10, "Grizzly Bears".to_owned()),
        (10, "Lightning Bolt".to_owned()),
    ];
    let start = StartGame {
        seed,
        format: Format::shared_deck(),
        decks: vec![deck, Vec::new()],
        humans: vec![Seat::P0],
        agents: StartGame::others(2, &[Seat::P0], "random"),
        stops: StopsSetting::EXACT,
        sideboards: Vec::new(),
        ante: false,
        supplements: Vec::new(),
    };
    Game::new(&CARDS, &start, SESSION).expect("valid shared-deck game")
}

#[test]
fn edit_create_in_hand_survives_sbas_and_replays() {
    let mut game = start_two_player_game(12);
    to_human_main_phase(&mut game);

    let hand_before = game.state().zone(ZoneKey::Of(Seat::P0, Zone::Hand)).count() as usize;
    let bears_ix: LargeCardIx = game
        .table()
        .index_named("Grizzly Bears")
        .expect("Grizzly Bears in table");

    game.edit(
        Edit::Create {
            card: bears_ix,
            zone: Zone::Hand,
            owner: Seat::P0,
        },
        true,
    )
    .expect("create in hand with rules succeeds");

    let hand_after = game
        .state()
        .zone(ZoneKey::Of(Seat::P0, Zone::Hand))
        .sorted(|s| s);
    assert_eq!(
        hand_after.len(),
        hand_before + 1,
        "created card in hand must survive state-based actions"
    );
    assert!(
        hand_after
            .iter()
            .all(|&s| !game.state().object(s).is_token()),
        "cards created in hand must not carry Flag::Token"
    );

    let replayed = save_and_replay(&game);
    assert_eq!(
        replayed
            .state()
            .zone(ZoneKey::Of(Seat::P0, Zone::Hand))
            .count() as usize,
        hand_before + 1
    );
}

#[test]
fn edit_create_in_shared_deck_zones() {
    let mut game = start_shared_deck_game(13);
    to_human_main_phase(&mut game);

    let lib_before = game.state().library(Seat::P0).len();
    let gy_before = game.state().graveyard(Seat::P0).len();
    let bears_ix: LargeCardIx = game
        .table()
        .index_named("Grizzly Bears")
        .expect("Grizzly Bears in table");

    game.edit(
        Edit::Create {
            card: bears_ix,
            zone: Zone::Library,
            owner: Seat::P1,
        },
        true,
    )
    .expect("create in shared library succeeds");
    assert_eq!(game.state().library(Seat::P0).len(), lib_before + 1);
    let top_lib = *game
        .state()
        .library(Seat::P0)
        .last()
        .expect("library has created card");
    assert_eq!(
        game.state().definition_name(game.table(), top_lib),
        "Grizzly Bears"
    );
    assert_eq!(game.state().object(top_lib).owner(), None);
    assert!(!game.state().object(top_lib).is_token());

    game.edit(
        Edit::Create {
            card: bears_ix,
            zone: Zone::Graveyard,
            owner: Seat::P1,
        },
        true,
    )
    .expect("create in shared graveyard succeeds");
    assert_eq!(game.state().graveyard(Seat::P0).len(), gy_before + 1);
    let top_gy = *game
        .state()
        .graveyard(Seat::P0)
        .last()
        .expect("graveyard has created card");
    assert_eq!(
        game.state().definition_name(game.table(), top_gy),
        "Grizzly Bears"
    );
    assert_eq!(game.state().object(top_gy).owner(), None);
    assert!(!game.state().object(top_gy).is_token());

    let replayed = save_and_replay(&game);
    assert_eq!(replayed.state().library(Seat::P0).len(), lib_before + 1);
    assert_eq!(replayed.state().graveyard(Seat::P0).len(), gy_before + 1);
}

#[test]
fn edit_move_stack_to_stack_is_noop() {
    let mut game = start_two_player_game(14);
    to_human_main_phase(&mut game);

    let mountain_ix: LargeCardIx = game
        .table()
        .index_named("Mountain")
        .expect("Mountain in table");
    game.edit(
        Edit::Create {
            card: mountain_ix,
            zone: Zone::Battlefield,
            owner: Seat::P0,
        },
        false,
    )
    .expect("create Mountain");
    if first_hand_named(&game, Seat::P0, "Lightning Bolt").is_none() {
        let bolt_in_lib = game
            .state()
            .library(Seat::P0)
            .iter()
            .copied()
            .find(|&s| game.state().definition_name(game.table(), s) == "Lightning Bolt")
            .expect("Lightning Bolt in library");
        game.edit(
            Edit::Move {
                object: to_large_slot(bolt_in_lib),
                zone: Zone::Hand,
                position: None,
            },
            false,
        )
        .expect("move Lightning Bolt to hand");
    }

    let mut cast_started = false;
    for _ in 0..20 {
        while game.next_view().is_some() {}
        if !game.state().stack().is_empty()
            && matches!(game.state().pending(), Pending::None)
            && game.open().is_some()
        {
            break;
        }
        let open = game.open().expect("human decision open");
        let view = game.view_for(Seat::P0);
        let Status::Deciding { decision: d } = view.status else {
            panic!("expected human deciding status");
        };
        let idx = if cast_started {
            0
        } else {
            cast_started = true;
            d.candidates
                .iter()
                .position(|c| format!("{:?}", c.label).contains("Lightning Bolt"))
                .expect("Lightning Bolt castable")
        };
        let answer = open
            .answer(open.id(), CandidateIndex(idx as u16))
            .expect("valid candidate");
        game.choose(answer);
    }
    assert_eq!(game.state().stack().len(), 1);
    let spell_slot = to_large_slot(
        game.state().stack()[0]
            .spell()
            .expect("spell on stack")
            .slot,
    );

    game.edit(
        Edit::Move {
            object: spell_slot,
            zone: Zone::Stack,
            position: None,
        },
        false,
    )
    .expect("stack-to-stack move must be a no-op");
    assert_eq!(game.state().stack().len(), 1);
    assert_eq!(
        game.state().stack()[0]
            .spell()
            .expect("spell still on stack")
            .slot
            .to(),
        Some(spell_slot)
    );

    let replayed = save_and_replay(&game);
    assert_eq!(replayed.state().stack().len(), 1);
}
