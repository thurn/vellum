//! Saves record each answer by what it does (`vellum_session::save`): a game replays from one
//! though its candidates move, and where the record and the
//! game part, replay goes on only where the rules leave nothing to choose. A version 1 save
//! upgrades by replaying.

use crate::common::{before_v16, english};
use vellum_cards::CARDS;
use vellum_cards::decks::test_pairing;
use vellum_session::migrate;
use vellum_session::perturb::{self, Order, Perturbation};
use vellum_session::protocol::Side;
use vellum_session::replay::{Entry, FORMAT_VERSION};
use vellum_session::save::{Act, Chosen, Described, Kind, Obj};
use vellum_session::{
    CandidateIndex, Game, PlayerView, ReplayFile, Seat, SessionError, SessionId, StartGame, Status,
    StopsSetting,
};

const SESSION: SessionId = SessionId(1);

fn owned(deck: &[(u8, &str)]) -> Vec<(u8, String)> {
    deck.iter().map(|&(n, name)| (n, name.to_owned())).collect()
}

/// A game against the random agent between the two fixed test decks, shuffled by `seed`, the
/// human asked at every priority. The tests below look for answers of particular kinds in the
/// games these seeds deal, so they play decks that do not change as cards are written.
fn start(seed: u64) -> StartGame {
    StartGame {
        format: vellum_session::Format::CONSTRUCTED,
        seed,
        decks: test_pairing(seed).iter().map(|d| owned(d.list)).collect(),
        humans: vec![Seat::P0],
        agents: StartGame::others(2, &[Seat::P0], "random"),
        stops: StopsSetting::EXACT,
        sideboards: Vec::new(),
        ante: false,
        supplements: Vec::new(),
    }
}

/// One of the human's answers: where it went in the log, and among how many candidates.
struct Answered {
    at: usize,
    candidates: usize,
}

/// A game played to the human's `answers`th decision by a fixed script, never the agent's
/// stream; returns it, the view there, and each answer.
fn played(seed: u64, answers: usize) -> (Game, PlayerView, Vec<Answered>) {
    let mut game = Game::new(&CARDS, &start(seed), SESSION).unwrap();
    let mut view = to_human(&mut game);
    let mut log = Vec::new();
    for _ in 0..answers {
        let Status::Deciding { decision } = &view.status else {
            panic!("the game ended early: {:?}", view.status);
        };
        let n = decision.candidates.len();
        log.push(Answered {
            at: game.replay().log.len(),
            candidates: n,
        });
        let index = CandidateIndex(((decision.id.seq * 7 + 3) % n as u32) as u16);
        game.choose(game.answer(decision.id, index).unwrap());
        view = to_human(&mut game);
    }
    (game, view, log)
}

fn to_human(game: &mut Game) -> PlayerView {
    let mut last = None;
    while let Some(view) = game.next_view() {
        last = Some(view);
    }
    last.expect("the game plays on from where it is")
}

fn chosen(entry: &Entry) -> &Chosen {
    match entry {
        Entry::Choice(c) => c,
        entry => panic!("not an answer: {entry:?}"),
    }
}

fn replayed(file: &ReplayFile) -> Result<PlayerView, SessionError> {
    Game::from_replay(&CARDS, file, SESSION).map(|(_, view)| view)
}

#[test]
fn a_save_describes_each_answer_by_what_it_does() {
    let (game, _, _) = played(3, 30);
    let file = game.replay();
    assert_eq!(file.format_version, FORMAT_VERSION);
    let mut kinds = std::collections::HashSet::new();
    for entry in &file.log {
        if let Entry::Choice(c) | Entry::Auto(c) = entry {
            let what = c.what.as_ref().expect("every answer says what it does");
            kinds.insert(format!("{:?}", what.kind));
        }
    }
    assert!(kinds.len() > 2, "{kinds:?}");
    let json = serde_json::to_string(file).unwrap();
    assert_eq!(&serde_json::from_str::<ReplayFile>(&json).unwrap(), file);
}

#[test]
fn a_save_replays_the_same_with_its_candidates_listed_the_other_way() {
    let (game, view, _) = played(3, 30);
    let reversed = Perturbation {
        order: Order::Reversed,
        ..Perturbation::default()
    };
    let (again, replayed) = perturb::with(reversed, || {
        Game::from_replay(&CARDS, game.replay(), SESSION)
    })
    .unwrap();
    // The same answers, though identical objects may have traded places.
    let acts = |file: &ReplayFile| -> Vec<Option<Described>> {
        file.log
            .iter()
            .filter_map(|e| match e {
                Entry::Choice(c) | Entry::Auto(c) => Some(c.what.clone()),
                _ => None,
            })
            .collect()
    };
    assert_eq!(acts(again.replay()), acts(game.replay()));
    assert_eq!(replayed.turn, view.turn);
    assert_eq!(
        (
            replayed.players.you().life,
            replayed.players.at(Side::OPPONENT).life
        ),
        (
            view.players.you().life,
            view.players.at(Side::OPPONENT).life
        )
    );
}

/// `file` as version 1 recorded it: each answer by its index alone, nothing chance produced,
/// no checkpoints and no version.
fn version_1(file: &ReplayFile) -> serde_json::Value {
    let mut old = file.clone();
    old.commit = None;
    old.chooser = None;
    old.log.retain(|e| {
        !matches!(
            e,
            Entry::Reveal { .. } | Entry::Flip { .. } | Entry::Checkpoint(_)
        )
    });
    for entry in &mut old.log {
        if let Entry::Choice(c) | Entry::Auto(c) = entry {
            c.what = None;
        }
    }
    let mut json = serde_json::to_value(&old).unwrap();
    json.as_object_mut().unwrap().remove("formatVersion");
    assert!(
        json.to_string().contains("{\"choice\":"),
        "answers as bare indices"
    );
    json
}

/// `file`'s log without what `keep` rejects.
fn only(file: &ReplayFile, keep: impl Fn(&Entry) -> bool) -> Vec<Entry> {
    file.log.iter().filter(|e| keep(e)).cloned().collect()
}

#[test]
fn a_version_1_save_upgrades_to_version_2_by_replaying() {
    for (seed, answers) in [(4, 30), (6, 60)] {
        let (game, view, _) = played(seed, answers);
        let old = version_1(game.replay());
        let v1: ReplayFile = serde_json::from_value(old.clone()).unwrap();
        assert_eq!(v1.format_version, 1);
        assert_eq!(replayed(&v1).unwrap(), view);
        let v2: ReplayFile =
            serde_json::from_value(migrate::CHAIN[0](old, &CARDS).unwrap()).unwrap();
        assert_eq!(v2.format_version, 2);
        assert_eq!(v2.chooser, None);
        // Each answer again, by what it does.
        assert_eq!(
            v2.log,
            only(game.replay(), |e| !matches!(
                e,
                Entry::Reveal { .. } | Entry::Flip { .. } | Entry::Checkpoint(_)
            ))
        );
        assert_eq!(replayed(&v2).unwrap(), view);
    }
}

#[test]
fn a_loaded_version_1_save_is_in_the_format_of_today() {
    let (game, view, _) = played(4, 30);
    let dir = std::env::temp_dir().join(format!("vellum-migrate-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("v1.json");
    std::fs::write(&path, version_1(game.replay()).to_string()).unwrap();
    let loaded = ReplayFile::load(&path, &vellum_cards::CARDS);
    std::fs::remove_dir_all(&dir).unwrap();
    let loaded = loaded.unwrap();
    assert_eq!(loaded.format_version, FORMAT_VERSION);
    assert_eq!(loaded.chooser, game.replay().chooser);
    // Re-recorded on this build, with the objects answers name marked as named before
    // versions 5, 6, 13 and 14, as every version 4 file's are.
    assert_eq!(
        loaded.log,
        before_v5(&only(game.replay(), |e| !matches!(e, Entry::Checkpoint(_))))
    );
    assert_eq!(replayed(&loaded).unwrap(), before_v16(view));
}

/// `log` with each object its answers name marked as named before versions 5, 6, 13 and 14
/// ([`Obj::before_v5`], [`Obj::before_v6`], [`Obj::before_v13`], [`Obj::before_v14`]), and
/// each answer as made before version 15 ([`Described::elapsed`]), as a version 4 file's are
/// once loaded.
fn before_v5(log: &[Entry]) -> Vec<Entry> {
    fn mark(value: &mut serde_json::Value) {
        match value {
            serde_json::Value::Object(fields) => {
                if fields.contains_key("zone") && fields.contains_key("controller") {
                    fields.insert("beforeV5".to_owned(), true.into());
                    fields.insert("beforeV6".to_owned(), true.into());
                    fields.insert("beforeV13".to_owned(), true.into());
                    fields.insert("beforeV14".to_owned(), true.into());
                }
                fields.values_mut().for_each(mark);
            }
            serde_json::Value::Array(items) => items.iter_mut().for_each(mark),
            _ => {}
        }
    }
    log.iter()
        .map(|e| {
            let mut v = serde_json::to_value(e).unwrap();
            if matches!(e, Entry::Choice(_) | Entry::Auto(_)) {
                mark(&mut v);
                for answer in v.as_object_mut().unwrap().values_mut() {
                    answer
                        .as_object_mut()
                        .unwrap()
                        .insert("beforeV15".to_owned(), true.into());
                }
            }
            serde_json::from_value(v).unwrap()
        })
        .collect()
}

#[test]
fn a_version_14_save_orders_its_answers_by_turn_number() {
    let (game, view, _) = played(4, 30);
    let mut old = serde_json::to_value(game.replay()).unwrap();
    old["formatVersion"] = 14.into();
    let loaded = migrate::to_current(old, &CARDS).unwrap();
    assert_eq!(loaded.format_version, FORMAT_VERSION);
    let answers: Vec<&Chosen> = loaded
        .log
        .iter()
        .filter_map(|e| match e {
            Entry::Choice(c) | Entry::Auto(c) => Some(c),
            _ => None,
        })
        .collect();
    assert!(!answers.is_empty());
    for c in answers {
        assert_eq!(c.what.as_ref().unwrap().elapsed, None, "{c:?}");
    }
    assert!(
        serde_json::to_string(&loaded)
            .unwrap()
            .contains("\"beforeV15\":true")
    );
    assert_eq!(replayed(&loaded).unwrap(), before_v16(view));
}

#[test]
fn a_version_1_save_that_no_longer_replays_does_not_upgrade() {
    let (game, _, _) = played(4, 30);
    let mut old = version_1(game.replay());
    for entry in old["log"].as_array_mut().unwrap() {
        if let Some(index) = entry.get_mut("choice") {
            *index = 900.into();
        }
    }
    let Err(SessionError::BadReplay { reason }) = migrate::to_current(old, &CARDS) else {
        panic!("a version 1 save that does not replay upgraded");
    };
    let reason = english(&reason);
    assert!(reason.contains("version 1 does not replay"), "{reason}");
}

#[test]
fn a_decision_the_record_lacks_is_answered_when_it_has_one_candidate() {
    let (mut file, view, at) = (0..32)
        .find_map(|seed| {
            let (game, view, answers) = played(seed, 40);
            let file = game.replay();
            // Not the last answer, where the record would simply end sooner, and not followed
            // by an identical answer in the same step (which would legally fill the gap instead
            // of forcing replay to answer the lone candidate itself).
            let lone = answers[..answers.len() - 1].iter().rev().find(|a| {
                if a.candidates != 1 {
                    return false;
                }
                let c = chosen(&file.log[a.at]);
                let next = file.log[a.at + 1..].iter().find_map(|e| match e {
                    Entry::Choice(next) => Some(next),
                    _ => None,
                });
                next.is_some_and(|n| {
                    n.when() != c.when()
                        || n.what.as_ref().map(|w| &w.act) != c.what.as_ref().map(|w| &w.act)
                })
            })?;
            Some((file.clone(), view, lone.at))
        })
        .expect("an exact stop with only a pass");
    file.log.remove(at);
    assert_eq!(replayed(&file).unwrap(), view);
}

#[test]
fn a_priority_the_record_lacks_before_its_next_step_is_passed() {
    let (mut file, view, at) = (0..32)
        .find_map(|seed| {
            let (game, view, answers) = played(seed, 60);
            let file = game.replay();
            // A pass that could have done something else, the human's last in its step.
            let next_when = |at: usize| {
                file.log[at + 1..].iter().find_map(|e| match e {
                    Entry::Choice(c) => c.when(),
                    _ => None,
                })
            };
            let pass = answers.iter().find(|a| {
                let c = chosen(&file.log[a.at]);
                a.candidates > 1
                    && c.is_priority_pass()
                    && next_when(a.at).is_some_and(|next| Some(next) > c.when())
            })?;
            Some((file.clone(), view, pass.at))
        })
        .expect("a pass with something to cast");
    file.log.remove(at);
    assert_eq!(replayed(&file).unwrap(), view);
}

/// A priority the record lacks, passed unasked, though a card the record reveals after the
/// answer before it comes only once that priority is passed: here the upkeep's priority before
/// the draw step's reveal. Replay used to require every outcome logged after an answer to have
/// happened before the next decision, so it gave up and rebuilt the game from the turn's
/// beginning.
#[test]
fn a_priority_the_record_lacks_before_a_reveal_is_passed() {
    let (mut file, view, at) = (0..32)
        .find_map(|seed| {
            let (game, view, answers) = played(seed, 60);
            let file = game.replay();
            let next_when = |at: usize| {
                file.log[at + 1..].iter().find_map(|e| match e {
                    Entry::Choice(c) => c.when(),
                    _ => None,
                })
            };
            let pass = answers.iter().find(|a| {
                let c = chosen(&file.log[a.at]);
                a.candidates > 1
                    && c.is_priority_pass()
                    && matches!(file.log.get(a.at + 1), Some(Entry::Reveal { .. }))
                    && next_when(a.at).is_some_and(|next| Some(next) > c.when())
            })?;
            Some((file.clone(), view, pass.at))
        })
        .expect("a pass before a reveal");
    file.log.remove(at);
    assert_eq!(replayed(&file).unwrap(), view);
}

#[test]
fn a_recorded_pass_where_no_priority_is_open_is_skipped() {
    let (game, view, answers) = played(6, 60);
    let file = game.replay();
    let asked = answers
        .iter()
        .find(|a| {
            a.candidates > 1
                && chosen(&file.log[a.at])
                    .what
                    .as_ref()
                    .is_some_and(|w| w.kind != Kind::Priority)
        })
        .expect("a question other than priority");
    let (turn, step) = chosen(&file.log[asked.at]).when().unwrap();
    let elapsed = chosen(&file.log[asked.at]).what.as_ref().unwrap().elapsed;
    let mut file = file.clone();
    let pass = Chosen {
        index: 0,
        continuation: false,
        what: Some(Described {
            player: 0,
            decider: None,
            turn,
            elapsed,
            step,
            ordinal: None,
            kind: Kind::Priority,
            before_v10: None,
            act: Act::Pass,
            nth: None,
        }),
    };
    file.log.insert(asked.at, Entry::Choice(pass));
    assert_eq!(replayed(&file).unwrap(), view);
}

#[test]
fn a_recorded_halt_the_game_no_longer_makes_is_skipped() {
    let (game, view, answers) = played(7, 20);
    let mut file = game.replay().clone();
    file.log.insert(answers[10].at, Entry::Halt);
    assert_eq!(replayed(&file).unwrap(), view);
}

/// A game played by the same script as [`played`] up to the human's first answer that plays a
/// card, and where that answer went in the log. Which game has one depends on the shuffle, so
/// it looks through seeds until one does.
fn played_to_a_card() -> (Game, usize) {
    for seed in 0..32 {
        let mut game = Game::new(&CARDS, &start(seed), SESSION).unwrap();
        let mut view = to_human(&mut game);
        for _ in 0..60 {
            let Status::Deciding { decision } = &view.status else {
                break;
            };
            let at = game.replay().log.len();
            let n = decision.candidates.len() as u32;
            let index = CandidateIndex(((decision.id.seq * 7 + 3) % n) as u16);
            game.choose(game.answer(decision.id, index).unwrap());
            view = to_human(&mut game);
            if let Entry::Choice(Chosen {
                what:
                    Some(Described {
                        act: Act::PlayLand { .. } | Act::Cast { .. },
                        ..
                    }),
                ..
            }) = &game.replay().log[at]
            {
                return (game, at);
            }
        }
    }
    panic!("no game of 32 has the scripted human play a card");
}

#[test]
fn an_answer_no_candidate_does_stops_the_replay_naming_the_step() {
    let (game, cast) = played_to_a_card();
    let mut file = game.replay().clone();
    let Entry::Choice(Chosen {
        what:
            Some(Described {
                act: Act::PlayLand { card, .. } | Act::Cast { card, .. },
                ..
            }),
        ..
    }) = &mut file.log[cast]
    else {
        unreachable!("found above");
    };
    *card = Obj {
        name: "No Such Card".to_owned(),
        ..card.clone()
    };
    // With no turn's beginning to rebuild from (`tests/checkpoints.rs`).
    file.log.retain(|e| !matches!(e, Entry::Checkpoint(_)));
    let Err(SessionError::BadReplay { reason }) = replayed(&file) else {
        panic!("the replay goes on past an answer no candidate does");
    };
    let reason = english(&reason);
    assert!(reason.starts_with("turn "), "{reason}");
    assert!(reason.contains("No Such Card"), "{reason}");
}

/// These files were written by `ReplayFile::dealt` and `ReplayFile::to_bytes`
/// before replays used mode IDs. Keep the bytes so migrations can decode the old schema.
fn historical_deals() -> [(&'static [u8], StartGame); 3] {
    use vellum_card::{StepSet, TurnStep};
    use vellum_session::Format;

    let smart_stops = StopsSetting {
        full_control: false,
        yours: StepSet::of(&[
            TurnStep::PrecombatMain,
            TurnStep::DeclareAttackers,
            TurnStep::DeclareBlockers,
            TurnStep::PostcombatMain,
        ]),
        theirs: StepSet::of(&[
            TurnStep::DeclareAttackers,
            TurnStep::DeclareBlockers,
            TurnStep::End,
        ]),
        auto_tap: true,
        auto_order: true,
        auto_replacement: true,
    };
    [
        (
            include_bytes!("../../../../modules/dandan/saves/shared_deck_before_mode_ids.json"),
            StartGame {
                seed: 5,
                format: Format::shared_deck(),
                decks: vec![
                    owned(&[(10, "Dandân"), (10, "Memory Lapse"), (60, "Island")]),
                    vec![],
                ],
                humans: vec![Seat::P1],
                agents: vec![(Seat::P0, "random".to_owned())],
                stops: smart_stops,
                sideboards: vec![],
                ante: false,
                supplements: Vec::new(),
            },
        ),
        (
            include_bytes!(
                "../../../../modules/commander/saves/commander_two_seats_before_mode_ids.json"
            ),
            StartGame {
                seed: 17,
                format: Format::commander(),
                decks: vec![owned(&[(99, "Island")]), owned(&[(99, "Mountain")])],
                humans: vec![Seat::P0],
                agents: vec![(Seat::P1, "greedy".to_owned())],
                stops: StopsSetting {
                    full_control: true,
                    ..smart_stops
                },
                sideboards: vec![
                    owned(&[(1, "Talrand, Sky Summoner")]),
                    owned(&[(1, "Krenko, Mob Boss")]),
                ],
                ante: false,
                supplements: Vec::new(),
            },
        ),
        (
            include_bytes!(
                "../../../../modules/commander/saves/commander_four_seats_before_mode_ids.json"
            ),
            StartGame {
                seed: 41,
                format: Format::commander(),
                decks: vec![
                    owned(&[(99, "Swamp")]),
                    owned(&[(99, "Island")]),
                    owned(&[(99, "Forest")]),
                    owned(&[(99, "Mountain")]),
                ],
                humans: vec![Seat::P2, Seat::P0],
                agents: vec![
                    (Seat::P1, "greedy".to_owned()),
                    (Seat::P3, "random".to_owned()),
                ],
                stops: StopsSetting {
                    auto_tap: false,
                    ..smart_stops
                },
                sideboards: vec![
                    owned(&[(1, "Syr Konrad, the Grim")]),
                    owned(&[(1, "Talrand, Sky Summoner")]),
                    owned(&[(1, "Ghalta, Primal Hunger")]),
                    owned(&[(1, "Krenko, Mob Boss")]),
                ],
                ante: false,
                supplements: Vec::new(),
            },
        ),
    ]
}

#[test]
fn pre_migration_mode_saves_capture_the_original_setup() {
    use vellum_module::DeckRole;

    for (bytes, expected) in historical_deals() {
        let old: serde_json::Value = serde_json::from_slice(bytes).unwrap();
        assert_eq!(old["formatVersion"], 22);
        let file = migrate::to_current(old, &CARDS).unwrap();
        let id = if expected.format.decks().contains(&DeckRole::SharedLibrary) {
            "dandan"
        } else {
            "commander"
        };
        assert_eq!(file.format_version, FORMAT_VERSION);
        assert_eq!(file.mode_id, id);
        assert_eq!(file.modules.len(), 1);
        assert_eq!(file.modules[0].id, id);
        assert_eq!(file.modules[0].save_version, 1);
        assert_eq!(file.decks.len(), expected.decks.len());
        let current = serde_json::to_value(&file).unwrap();
        assert!(current.get("format").is_none());
        assert_eq!(migrate::to_current(current, &CARDS).unwrap(), file);
        assert!(file.log.is_empty());
        assert_eq!(file.start().unwrap(), expected);
    }
}

#[test]
fn optional_setup_decodes_at_the_same_save_version() {
    use vellum_session::replay::SetupStep;

    let [(bytes, _), ..] = historical_deals();
    let legacy = serde_json::from_slice(bytes).unwrap();
    let previous = migrate::to_current(legacy, &CARDS).unwrap();
    let mut sample = serde_json::to_value(&previous).unwrap();
    assert!(sample.get("setup").is_none());
    assert!(
        migrate::to_current(sample.clone(), &CARDS)
            .unwrap()
            .setup
            .is_empty()
    );

    sample["setup"] = serde_json::json!([{"shuffle": {"player": 0}}]);
    let with_setup = migrate::to_current(sample.clone(), &CARDS).unwrap();
    assert_eq!(with_setup.format_version, previous.format_version);
    assert_eq!(with_setup.setup, [SetupStep::Shuffle { player: 0 }]);
    assert_eq!(with_setup.start().unwrap(), previous.start().unwrap());

    sample["setup"] = serde_json::json!([{"shuffle": {"player": "zero"}}]);
    assert!(matches!(
        migrate::to_current(sample, &CARDS),
        Err(SessionError::BadReplay { .. })
    ));
}

#[test]
fn mode_saves_reject_unknown_or_newer_data_before_writing() {
    let bytes = include_bytes!("../../../../modules/dandan/saves/shared_deck_before_mode_ids.json");
    let old: serde_json::Value = serde_json::from_slice(bytes).unwrap();
    let mut alias = old.clone();
    alias["format"] = "dandan".into();
    let file = migrate::to_current(alias, &CARDS).unwrap();
    assert_eq!(file, migrate::to_current(old, &CARDS).unwrap());
    let mut invalid = file.clone();
    invalid.modules[0].save_version += 1;
    assert!(matches!(
        invalid.to_bytes(),
        Err(SessionError::BadReplay { .. })
    ));
    assert!(matches!(
        migrate::to_current(serde_json::to_value(&invalid).unwrap(), &CARDS),
        Err(SessionError::BadReplay { .. })
    ));
    let mut unknown = file.clone();
    unknown.mode_id = "unavailable".into();
    assert!(matches!(
        unknown.start(),
        Err(SessionError::BadReplay { .. })
    ));
    let mut newer = file;
    newer.format_version += 1;
    assert!(matches!(
        newer.to_bytes(),
        Err(SessionError::NewerFormat { .. })
    ));
}

#[test]
fn a_shared_deck_save_replays_a_free_mulligan() {
    let start = StartGame {
        format: vellum_session::Format::shared_deck(),
        seed: 5,
        decks: vec![vec![(80, "Island".to_owned())], Vec::new()],
        humans: vec![Seat::P0],
        agents: StartGame::others(2, &[Seat::P0], "random"),
        stops: StopsSetting::EXACT,
        sideboards: Vec::new(),
        ante: false,
        supplements: Vec::new(),
    };
    let mut game = Game::new(&CARDS, &start, SESSION).unwrap();
    let mut view = to_human(&mut game);

    // Answer PlayOrDraw if human goes first on the flip, then take a free mulligan, then keep.
    let mut took_free = false;
    for _ in 0..8 {
        let Status::Deciding { decision } = &view.status else {
            break;
        };
        let pick = if took_free {
            None
        } else {
            decision.candidates.iter().position(|c| {
                matches!(c.option, vellum_protocol::protocol::Candidate::FreeMulligan)
            })
        };
        let index = match pick {
            Some(i) => {
                took_free = true;
                CandidateIndex(i as u16)
            }
            None => CandidateIndex(0),
        };
        game.choose(game.answer(decision.id, index).unwrap());
        view = to_human(&mut game);
        if took_free
            && !matches!(
                &view.status,
                Status::Deciding { decision }
                    if matches!(
                        decision.kind,
                        vellum_protocol::protocol::Kind::PlayOrDraw
                            | vellum_protocol::protocol::Kind::KeepOrMulligan
                    )
            )
        {
            break;
        }
    }
    assert!(
        took_free,
        "expected a free mulligan with an 80-land shared deck"
    );

    let file = game.replay();
    assert!(file.log.iter().any(|e| matches!(
        e,
        Entry::Choice(Chosen {
            what: Some(Described {
                act: Act::FreeMulligan,
                ..
            }),
            ..
        })
    )));
    let json = serde_json::to_string(file).unwrap();
    let parsed: ReplayFile = serde_json::from_str(&json).unwrap();
    let reversed = Perturbation {
        order: Order::Reversed,
        ..Perturbation::default()
    };
    let (_, replayed_view) =
        perturb::with(reversed, || Game::from_replay(&CARDS, &parsed, SESSION)).unwrap();
    assert_eq!(replayed_view.players, view.players);
}

// A crash after the writer flushes but before the coordinator publishes must leave
// the editor recoverable, including a submitted match-only basic.
#[test]
fn best_of_three_save_restores_ante_locks_and_the_next_deal() {
    use vellum_cards::names::{ISLAND, SWAMP};
    use vellum_protocol::match_play::{MatchChange, MatchPhase};
    use vellum_session::Sessions;
    use vellum_session::ipc::SubmitSideboardRequest;

    let dir = tempfile::tempdir().unwrap();
    let open = || Sessions::new(&CARDS, Some(dir.path().to_owned()), |_| {}).on_calling_thread();
    let mut opening = start(3);
    opening.humans.push(Seat::P1);
    opening.agents.clear();
    opening.decks = vec![vec![(60, ISLAND.to_owned())], vec![(60, SWAMP.to_owned())]];
    opening.ante = true;
    opening.stops = StopsSetting::SMART;
    let (id, first) = saved_ante_game(&open(), &opening);
    let sessions = open().with_match_checkpoint(|state, _, _| {
        if state.phase == MatchPhase::Sideboarding {
            return Err(SessionError::Ended);
        }
        Ok(())
    });
    assert_eq!(sessions.resume_latest().session, Some(first));
    sessions.concede(first).unwrap();
    assert_eq!(sessions.current().unwrap().view.status, Status::Stopped);
    sessions.close();

    let sessions = open().with_match_checkpoint(|state, _, _| {
        if state.game_number == 2 {
            return Err(SessionError::Ended);
        }
        Ok(())
    });
    let saves = sessions.saves();
    assert_eq!(saves.len(), 1);
    let name = &saves[0].name;
    assert!(sessions.find_latest().unfinished);
    assert_eq!(sessions.resume_save(name).unwrap().session, Some(first));
    let info = sessions.current().unwrap().view.match_view.unwrap();
    assert_eq!(info.match_id, id);
    assert_eq!(info.wins.opponent, 1);
    assert_eq!(
        info.sideboard.unwrap().opening.main,
        [(59, ISLAND.to_owned())]
    );
    let mine = SubmitSideboardRequest {
        match_id: id,
        completed_game: 1,
        main: opening.decks[0].clone(),
        basic_additions: vec![(1, ISLAND.to_owned())],
    };
    let other = SubmitSideboardRequest {
        main: opening.decks[1].clone(),
        basic_additions: vec![],
        ..mine.clone()
    };
    let lock = sessions.submit_sideboard(&mine).unwrap();
    assert!(sessions.submit_sideboard_as(Seat::P1, &other).is_err());
    sessions.close();

    let sessions = open();
    assert_eq!(sessions.resume_latest().session, Some(first));
    let info = sessions.current().unwrap().view.match_view.unwrap();
    assert_eq!(info.sideboard.unwrap().locked, Some(lock.locked.clone()));
    assert_eq!(info.changes.len(), 2);
    assert!(matches!(
        info.changes[1],
        MatchChange::BasicLandsAdded { .. }
    ));
    assert_eq!(sessions.submit_sideboard(&mine).unwrap(), lock);
    sessions.submit_sideboard_as(Seat::P1, &other).unwrap();
    let second = sessions.current().unwrap().session;
    assert!(second > first);
    sessions.close();
    let saves = sessions.saves();
    assert_eq!(saves.len(), 1);
    assert_ne!(&saves[0].name, name);
    // Simulate termination before the first decision reached disk.
    std::fs::remove_file(&saves[0].path).unwrap();
    let sessions = open();
    assert_eq!(sessions.resume_latest().session, Some(second));
    let replay = sessions.current_replay().unwrap();
    assert_eq!(replay.decks, opening.decks);
    assert_eq!(replay.sideboards[1], [(1, ISLAND.to_owned())]);
    assert_eq!(replay.seed, 4);
    assert_eq!(replay.chooser, Some(0));
    sessions.close();
    let sessions = open();
    assert_eq!(sessions.resume_save(name).unwrap().session, Some(second));
    assert_eq!(
        sessions
            .current()
            .unwrap()
            .view
            .match_view
            .unwrap()
            .wins
            .opponent,
        1
    );
    sessions.abandon(std::time::Duration::from_secs(1));
    assert!(open().saves().is_empty());
    assert!(!open().resume_latest().unfinished);
}

fn saved_ante_game(
    sessions: &vellum_session::Sessions,
    opening: &StartGame,
) -> (vellum_protocol::match_play::MatchId, SessionId) {
    use vellum_session::ipc::ChooseRequest;

    let (send, views) = std::sync::mpsc::channel();
    sessions.set_seat_views(Box::new(move |_, update| send.send(update.view).unwrap()));
    let (id, first) = sessions.start_match(opening).unwrap();
    for _ in 0..3 {
        let local = sessions.current().unwrap().view;
        let guest = views.try_iter().last().unwrap();
        let (seat, decision) = match (local.status, guest.status) {
            (Status::Deciding { decision }, _) => (Seat::P0, decision.id),
            (_, Status::Deciding { decision }) => (Seat::P1, decision.id),
            _ => panic!("expected a decision"),
        };
        sessions
            .choose_as(
                seat,
                ChooseRequest {
                    decision,
                    index: CandidateIndex(0),
                    continuation: None,
                },
            )
            .unwrap();
    }
    sessions.close();
    (id, first)
}
