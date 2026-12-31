//! A save states rules that have no frozen name in full, such as those of a game between teams.
//!
//! Each seat's deck is a few Islands, so that its player draws from an empty library within a few
//! turns and the games end quickly, whatever the agents do.

use std::sync::mpsc::channel;
use std::time::Duration;

use serde_json::{Value, json};
use vellum_cards::CARDS;
use vellum_cards::names::ISLAND;
use vellum_module::{
    AssignedDeck, Assignment, Deck, DeckList, DeckRole, FormatRules, Mode, StartingLife,
    StartingPlayer,
};
use vellum_module_testing::teams;
use vellum_protocol::{MatchLength, SelectedMode, StartRequest};
use vellum_session::protocol::{LossReason, OutcomeView, Side};
use vellum_session::replay::FORMAT_VERSION;
use vellum_session::{
    CandidateIndex, Format, Game, ReplayFile, Seat, SessionError, SessionId, Sessions, Status,
    corpus, migrate,
};

const SESSION: SessionId = SessionId(1);

/// A mode with the rules of `format` and no minimum deck, whose third seat has the most cards.
const fn mode(format: Format) -> Mode {
    Mode {
        assign: Some(|input, _| {
            let assigned = input.seats.iter().map(|choice| Assignment {
                seat: choice.seat,
                deck: AssignedDeck::Offered(
                    if choice.seat == Seat::P2 {
                        "long"
                    } else {
                        "short"
                    }
                    .to_owned(),
                ),
            });
            Ok(assigned.collect())
        }),
        ..Mode::new(
            "team-saves",
            vellum_module::Msg::screen_multiplayer,
            Format::new(FormatRules {
                minimum_deck: None,
                ..format.rules()
            }),
            &[
                Deck {
                    key: "short",
                    title: "Short",
                    lists: &[DeckList {
                        role: DeckRole::Library,
                        cards: &[(8, ISLAND)],
                    }],
                },
                Deck {
                    key: "long",
                    title: "Long",
                    lists: &[DeckList {
                        role: DeckRole::Library,
                        cards: &[(16, ISLAND)],
                    }],
                },
            ],
        )
    }
}

const SHARED: Mode = mode(teams::TWO_HEADED_GIANT);
const APART: Mode = mode(teams::ALTERNATING_TEAMS);

fn request(mode: &Mode) -> StartRequest {
    StartRequest {
        match_length: MatchLength::One,
        mode: Some(SelectedMode {
            id: mode.id.as_str().to_owned(),
            options: [].into(),
            module: None,
        }),
        format: None,
        opponents: Some(3),
        deck: "short".to_owned(),
        opponent_deck: None,
        agent: "random".to_owned(),
        seed: Some(7),
        fair: false,
        work: None,
        ante: false,
        supplements: Vec::new(),
    }
}

fn dealt(mode: &Mode) -> Game {
    Game::from_mode_request(&CARDS, &request(mode), mode, SESSION, &mut |_, _, _| {
        panic!("the mode asks nothing")
    })
    .unwrap()
}

/// `game` played until the human has given `answers` answers, each the first candidate, and is
/// asked again, or to its end.
fn play(game: &mut Game, answers: usize) {
    let mut given = 0;
    loop {
        if let Some(open) = game.open() {
            if given == answers {
                return;
            }
            given += 1;
            game.choose(open.answer(open.id(), CandidateIndex(0)).unwrap());
        }
        if game.next_view().is_none() && game.open().is_none() {
            return;
        }
    }
}

/// The save of a new game with every field of its rules, as JSON.
fn saved() -> Value {
    serde_json::from_slice(&dealt(&SHARED).replay().to_bytes().unwrap()).unwrap()
}

fn refusal(file: Value) -> String {
    match migrate::to_current(file, &CARDS) {
        Err(SessionError::BadReplay { reason }) => format!("{reason:?}"),
        other => panic!("expected a refusal: {other:?}"),
    }
}

#[test]
fn a_game_between_teams_is_saved_loaded_and_replayed_to_the_same_state() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("game.json");
    for (answers, over) in [(2, false), (usize::MAX, true)] {
        let mut game = dealt(&SHARED);
        play(&mut game, answers);
        game.replay().save(&path).unwrap();
        let file = ReplayFile::load(&path, &CARDS).unwrap();
        // The bytes, because a file leaves out sideboards that are all empty.
        assert_eq!(file.to_bytes().unwrap(), std::fs::read(&path).unwrap());
        assert_eq!(file.format, SHARED.format);
        assert_eq!(file.mode_id, SHARED.id.as_str());
        let (replayed, view) = Game::replay_exactly(&CARDS, &file, SESSION).unwrap();
        assert_eq!(matches!(view.status, Status::Over { .. }), over);
        assert_eq!(replayed.table().format(), SHARED.format);
        assert_eq!(replayed.state_hash(), game.state_hash(), "over: {over}");
    }
}

/// The names in the file are frozen: a changed one needs a new version and a migration.
#[test]
fn a_save_states_every_field_of_rules_without_a_name() {
    assert_eq!(
        saved()["rules"],
        json!({
            "zones": "perPlayer",
            "mulligan": "london",
            "seats": { "min": 4, "max": 4 },
            "startingLife": { "each": 30 },
            "decks": "library",
            "minimumDeck": null,
            "maximumSideboard": 0,
            "commanderDamage": null,
            "poison": 15,
            "starts": "playOrDraw",
            "teams": { "of": {
                "ofSeat": [0, 0, 1, 1, 0, 0],
                "sharedTurns": true,
                "sharedTotals": true,
                "leaders": [false, false, false, false, false, false],
                "hands": "all",
                "firstTeamSkipsDraw": true,
                "deployCreatures": false,
            } },
        })
    );
}

#[test]
fn every_team_format_is_read_back_from_its_save() {
    let mut file = dealt(&SHARED).replay().clone();
    let free = FormatRules {
        starting_life: StartingLife::Each(35),
        starts: StartingPlayer::Seat(Seat::P1),
        ..Format::commander().rules()
    };
    let formats = teams::ALL.map(|(_, format)| format);
    for format in formats.into_iter().chain([Format::new(free)]) {
        file.format = format;
        let json = serde_json::to_value(&file).unwrap();
        assert!(json["rules"].is_object());
        let read = migrate::to_current(json.clone(), &CARDS).unwrap();
        assert_eq!(read.format, format);
        assert_eq!(serde_json::to_value(&read).unwrap(), json);
    }
}

#[test]
fn a_frozen_name_still_states_its_rules() {
    for (name, format) in [
        ("constructed", Format::CONSTRUCTED),
        ("dandan", Format::shared_deck()),
        ("commander", Format::commander()),
    ] {
        let mut file = dealt(&SHARED).replay().clone();
        file.format = format;
        assert_eq!(serde_json::to_value(&file).unwrap()["rules"], name);
    }
}

#[test]
fn a_version_23_save_changes_only_its_version() {
    let old = json!({ "formatVersion": 23, "rules": "commander", "log": ["halt"] });
    let mut expected = old.clone();
    expected["formatVersion"] = 24.into();
    let migrated = migrate::upgrade(old, &CARDS, &migrate::CHAIN[..23]);
    assert_eq!(migrated.unwrap(), expected);
}

#[test]
fn rules_this_build_cannot_read_are_refused_with_the_reason() {
    type Change = fn(&mut Value);

    assert_eq!(saved()["formatVersion"], FORMAT_VERSION);
    let refused = |change: Change| {
        let mut file = saved();
        change(&mut file["rules"]);
        refusal(file)
    };
    let cases: [(Change, &str); 6] = [
        (|rules| rules["planes"] = 1.into(), "planes"),
        (|rules| rules["teams"]["of"]["range"] = 1.into(), "range"),
        (|rules| rules["mulligan"] = "paris".into(), "paris"),
        (
            |rules| {
                rules.as_object_mut().unwrap().remove("minimumDeck");
            },
            "minimumDeck",
        ),
        (
            |rules| rules["poison"] = 0.into(),
            "the poison limit must be positive",
        ),
        (|rules| *rules = "planechase".into(), "planechase"),
    ];
    for (change, named) in cases {
        let reason = refused(change);
        assert!(reason.contains(named), "{named}: {reason}");
    }
}

/// The human runs out of cards before their teammate, who wins the game for both.
#[test]
fn a_teammates_win_is_recorded_as_the_humans() {
    let folder = tempfile::tempdir().unwrap();
    let ledger = folder.path().join("games.jsonl");
    let (send, views) = channel();
    let sessions = Sessions::new(&CARDS, None, move |update| send.send(update).unwrap())
        .with_ledger(ledger.clone());
    sessions.start_mode(&request(&APART), &APART).unwrap();
    let outcome = loop {
        let update = views
            .recv_timeout(Duration::from_secs(120))
            .expect("the game goes on");
        match update.view.status {
            Status::Deciding { decision } => {
                sessions.choose(decision.id, CandidateIndex(0)).unwrap();
            }
            Status::Over { outcome } => break outcome,
            _ => {}
        }
    };
    let OutcomeView::Win { winner, reason, .. } = outcome else {
        panic!("nobody won: {outcome:?}");
    };
    assert_ne!(winner, Side::YOU);
    assert_ne!(reason, LossReason::Concede);
    let file = sessions.current_replay().unwrap();
    assert_eq!(file.seat_of(winner), Seat::P2.get());
    let line = std::fs::read_to_string(&ledger).unwrap();
    let entry: Value = serde_json::from_str(line.trim()).unwrap();
    assert_eq!(entry["result"], "win");
    // The corpus names the team by its first seat.
    let ending = corpus::check(&CARDS, &file, None).unwrap();
    assert_eq!(ending.outcome, corpus::Outcome::Won { seat: 0 });
}

/// A checkpoint lists the team's life and poison counters for each of its players, and a board
/// arranged from it has them once.
#[test]
fn a_checkpoint_keeps_a_teams_life_and_poison_counters() {
    use vellum_engine::state::CounterKind;
    use vellum_engine::{GameTable, Large, Number as _, Profile, State};
    use vellum_session::checkpoint::Checkpoint;

    let deck: &vellum_engine::Decklist = &[(10, ISLAND)];
    let mut table = GameTable::for_seats(SHARED.format, &CARDS, &[deck; 4], &[]).unwrap();
    table.enable_starting_player_counters();
    let mut played = State::<Large>::deal(&table, 5, Profile::EXACT).unwrap();
    played.board().begin_before_turn(3, Seat::P0);
    played.board().set_life(Seat::P1, 17);
    for (player, kind, count) in [
        (Seat::P1, CounterKind::Poison, 3),
        (Seat::P2, CounterKind::Energy, 2),
    ] {
        played.add_player_counters(player, kind, count).unwrap();
    }
    let text = serde_json::to_string(&Checkpoint::of(&table, &played)).unwrap();
    let saved: Checkpoint = serde_json::from_str(&text).unwrap();
    let mut arranged = State::<Large>::deal(&table, 5, Profile::EXACT).unwrap();
    saved.arrange(&table, &mut arranged, 5).unwrap();
    arranged.check_invariants(&table).unwrap();
    let of = |player| {
        (
            arranged.player(player).life().to_i64(),
            arranged.player_counters_of(player, CounterKind::Poison),
            arranged.player_counters_of(player, CounterKind::Energy),
        )
    };
    let [first, second, third, fourth] = [Seat::P0, Seat::P1, Seat::P2, Seat::P3].map(of);
    assert_eq!((first, second), ((17, 3, 0), (17, 3, 0)));
    assert_eq!((third, fourth), ((30, 0, 2), (30, 0, 0)));
}
