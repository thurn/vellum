//! Saves record the board as each turn begins (`vellum_session::checkpoint`): a replay checks
//! itself against each, and where it can no longer go on, the game is rebuilt from the latest
//! turn's beginning before it, unless something off the board would be lost.

use crate::common::english;
use vellum_cards::CARDS;
use vellum_cards::decks::{
    FORGETFUL_FISH, LEGACY_JESKAI_CONTROL_SIDEBOARD, test_deck, test_pairing,
};
use vellum_engine::Decklist;
use vellum_session::checkpoint::Checkpoint;
use vellum_session::replay::Entry;
use vellum_session::save::Act;
use vellum_session::{
    Game, PlayerView, ReplayFile, Seat, SessionError, SessionId, StartGame, Status, StopsSetting,
};

const SESSION: SessionId = SessionId(1);

#[test]
fn old_checkpoints_use_the_corrected_emblem_name() {
    let card = "Rowan, Scholar of Sparks // Will, Scholar of Frost";
    let old = serde_json::json!({
        "formatVersion": 21,
        "log": [{ "checkpoint": { "players": [{
            "emblems": [format!("{card} Emblem"), "Garruk Unleashed Emblem"],
            "hand": [card],
        }] } }],
    });
    let mut expected = old.clone();
    expected["formatVersion"] = 22.into();
    expected["log"][0]["checkpoint"]["players"][0]["emblems"][0] =
        "Rowan, Scholar of Sparks Emblem".into();
    let migrated =
        vellum_session::migrate::upgrade(old, &CARDS, &vellum_session::migrate::CHAIN[..21]);
    assert_eq!(migrated.unwrap(), expected);
}

fn owned(deck: &Decklist) -> Vec<(u8, String)> {
    deck.iter().map(|&(n, name)| (n, name.to_owned())).collect()
}

/// A game between the two test decks `seed` pairs, with the random agent in both seats.
fn control(seed: u64) -> StartGame {
    StartGame {
        format: vellum_session::Format::CONSTRUCTED,
        seed,
        decks: test_pairing(seed).map(|d| owned(d.list)).to_vec(),
        humans: vec![Seat::P0],
        agents: StartGame::others(2, &[Seat::P0], "random"),
        stops: StopsSetting::EXACT,
        sideboards: Vec::new(),
        ante: false,
        supplements: Vec::new(),
    }
}

/// Plays a game between the two test decks `seed` pairs to its end, or for 600 of the
/// human's decisions: the random agent in both seats, answering for the human as a stand-in.
fn played(seed: u64) -> (Game, PlayerView) {
    played_from(&control(seed))
}

/// Plays the game `start` begins as [`played`] does.
fn played_from(start: &StartGame) -> (Game, PlayerView) {
    let mut game = Game::new(&CARDS, start, SESSION).unwrap();
    game.set_stand_in("random").unwrap();
    let mut last = None;
    for _ in 0..600 {
        while let Some(view) = game.next_view() {
            last = Some(view);
        }
        if matches!(last.as_ref().unwrap().status, Status::Over { .. }) {
            break;
        }
        game.answer_by_stand_in();
    }
    while let Some(view) = game.next_view() {
        last = Some(view);
    }
    (game, last.unwrap())
}

/// Each checkpoint of `file`, with where it stands in the log.
fn checkpoints(file: &ReplayFile) -> Vec<(usize, &Checkpoint)> {
    file.log
        .iter()
        .enumerate()
        .filter_map(|(i, e)| match e {
            Entry::Checkpoint(c) => Some((i, &**c)),
            _ => None,
        })
        .collect()
}

/// `file` with the first land played or spell cast in the first turn whose beginning `pick`
/// takes made impossible, naming a card no deck has; and the board as that turn began.
fn broken(
    file: &ReplayFile,
    pick: impl Fn(&Checkpoint) -> bool,
) -> Option<(ReplayFile, Checkpoint)> {
    let marks = checkpoints(file);
    for (k, &(at, board)) in marks.iter().enumerate() {
        if !pick(board) {
            continue;
        }
        let end = marks.get(k + 1).map_or(file.log.len(), |&(i, _)| i);
        let mut broken = file.clone();
        let Some(card) = broken.log[at..end].iter_mut().find_map(|e| match e {
            Entry::Choice(c) => match &mut c.what.as_mut()?.act {
                Act::PlayLand { card, .. } | Act::Cast { card, .. } => Some(card),
                _ => None,
            },
            _ => None,
        }) else {
            continue;
        };
        "No Such Card".clone_into(&mut card.name);
        return Some((broken, board.clone()));
    }
    None
}

/// The board recorded first in `game`'s log.
fn first_board(game: &Game) -> &Checkpoint {
    checkpoints(game.replay())[0].1
}

#[test]
fn each_turn_s_board_is_recorded_and_replays() {
    let (game, view) = played(3);
    let file = game.replay();
    let turns: Vec<u16> = checkpoints(file).iter().map(|(_, c)| c.turn).collect();
    assert!(turns.len() >= 10, "{turns:?}");
    assert_eq!(turns, (1..=turns.len() as u16).collect::<Vec<_>>());
    let json = serde_json::to_string(file).unwrap();
    assert_eq!(&serde_json::from_str::<ReplayFile>(&json).unwrap(), file);
    let (again, replayed) = Game::from_replay(&CARDS, file, SESSION).unwrap();
    assert_eq!(replayed, view);
    assert_eq!(again.replay().log, file.log);
    assert_eq!(again.replay().from, None);
}

/// Rebuilds the game from each board of `game` that loses nothing off the board, checking
/// that it starts as the board stood. The boards rebuilt.
fn rebuild_each_board(game: &Game) -> Vec<Checkpoint> {
    let file = game.replay();
    let mut rebuilt = Vec::new();
    for (_, board) in checkpoints(file) {
        if board.lingering.is_some() {
            continue;
        }
        let from = ReplayFile {
            from: Some(Box::new(board.clone())),
            log: Vec::new(),
            ..file.clone()
        };
        let (again, view) = Game::from_replay(&CARDS, &from, SESSION).unwrap();
        assert_eq!(first_board(&again), board, "turn {}", board.turn);
        assert_eq!(view.turn.number, board.turn);
        rebuilt.push(board.clone());
    }
    rebuilt
}

#[test]
fn every_board_rebuilds_as_it_was() {
    let (game, _) = played(5);
    let rebuilt = rebuild_each_board(&game).len();
    assert!(rebuilt >= 10, "{rebuilt}");
}

/// A deck of basic lands and Cryptic Spires with two different pairs of colors circled.
fn circled(seed: u64) -> StartGame {
    use vellum_cards::names::{FOREST, GRIZZLY_BEARS};
    let deck: &Decklist = &[
        (12, "Cryptic Spires [WU]"),
        (12, "Cryptic Spires [BG]"),
        (12, FOREST),
        (24, GRIZZLY_BEARS),
    ];
    StartGame {
        decks: vec![owned(deck); 2],
        ..control(seed)
    }
}

/// A save names each marked card by its decklist entry, so a rebuilt board and the game's log
/// give every copy the colors its player circled (CR 207.5).
#[test]
fn a_board_with_circled_colors_rebuilds_as_it_was() {
    let (game, _) = played_from(&circled(3));
    let boards = rebuild_each_board(&game);
    let saved = serde_json::to_string(&boards).unwrap();
    for entry in ["Cryptic Spires [WU]", "Cryptic Spires [BG]"] {
        assert!(saved.contains(entry), "no board holds {entry}");
    }
    let file: ReplayFile = serde_json::from_slice(&game.replay().to_bytes().unwrap()).unwrap();
    assert_eq!(file.decks, circled(3).decks);
}

/// A player inspecting a land that they know sees the colors circled on it.
#[test]
fn a_view_shows_the_circled_colors() {
    let (_, view) = played_from(&circled(3));
    let shown: std::collections::BTreeSet<&str> = (view.objects.iter())
        .filter(|o| o.name.as_deref() == Some("Cryptic Spires"))
        .map(|o| o.chosen.as_deref().unwrap_or("nothing"))
        .collect();
    assert!(!shown.is_empty(), "the game played no Cryptic Spires");
    assert!(
        (shown.iter()).all(|&said| said == "White and Blue" || said == "Black and Green"),
        "{shown:?}"
    );
}

#[test]
fn a_deck_with_an_unmarked_cryptic_spires_starts_no_game() {
    let mut start = circled(3);
    start.decks[1][0].1 = "Cryptic Spires".to_owned();
    assert!(matches!(
        Game::new(&CARDS, &start, SESSION).err(),
        Some(SessionError::Deck { .. })
    ));
}

/// In the shared-deck format both sides of a board list the one library and graveyard. A
/// rebuild that placed the graveyard once for each side took its cards out of the library
/// twice, and one that ordered the library before the second side's exile was placed found
/// a card too many in it. A card of the shared library put into a player's hand, or onto the
/// battlefield or into exile under them, must be claimed for that player, or it goes to the
/// first player's zone.
#[test]
fn every_shared_deck_board_rebuilds_as_it_was() {
    let start = StartGame {
        format: vellum_session::Format::shared_deck(),
        decks: vec![owned(FORGETFUL_FISH), Vec::new()],
        ..control(8)
    };
    let (game, _) = played_from(&start);
    let rebuilt = rebuild_each_board(&game);
    let graveyards = rebuilt
        .iter()
        .filter(|b| !b.players[0].graveyard.is_empty())
        .count();
    assert!(
        rebuilt.len() >= 10 && graveyards >= 5,
        "{} {graveyards}",
        rebuilt.len()
    );
}

/// The active player's first Island stayed tapped when its last stun counter came off.
/// Rebuilding the upkeep must neither untap it nor remove another counter from the second.
#[test]
fn a_rebuild_keeps_the_result_of_the_untap_step_once() {
    use vellum_cards::names::{ISLAND, KAITO_BANE_OF_NIGHTMARES};

    let start = StartGame {
        decks: vec![
            vec![(60, ISLAND.into())],
            vec![(59, ISLAND.into()), (1, KAITO_BANE_OF_NIGHTMARES.into())],
        ],
        ..control(5)
    };
    let board: Checkpoint = serde_json::from_value(serde_json::json!({
        "turn": 3, "active": 0,
        "players": [
            {"life": 20, "hand": [], "graveyard": [], "library": 58},
            {"life": 20, "hand": [], "graveyard": [], "library": 60}
        ],
        "battlefield": [
            {"card": ISLAND, "owner": 0, "controller": 0, "tapped": true},
            {"card": ISLAND, "owner": 0, "controller": 0, "tapped": true,
             "counters": [{"kind": "stun", "count": 1}]}
        ]
    }))
    .unwrap();
    let game = Game::new(&CARDS, &start, SESSION).unwrap();
    let file = ReplayFile {
        from: Some(Box::new(board.clone())),
        log: Vec::new(),
        ..game.replay().clone()
    };
    let (mut again, _) = Game::from_replay(&CARDS, &file, SESSION).unwrap();
    assert_eq!(first_board(&again), &board);
    again.set_stand_in("random").unwrap();
    for _ in 0..100 {
        while again.next_view().is_some() {}
        if let Some((_, next)) = checkpoints(again.replay())
            .into_iter()
            .find(|(_, c)| c.turn == 5)
        {
            assert!(!next.battlefield[0].tapped);
            assert!(next.battlefield[1].tapped);
            assert!(next.battlefield[1].counters.is_empty());
            return;
        }
        again.answer_by_stand_in();
    }
    panic!("the next turn of the active player");
}

/// A rebuilt game is dealt with every sideboard card outside the game, so a board loses
/// nothing to a sideboard none of whose cards has entered the game.
#[test]
fn a_sideboard_outside_the_game_does_not_refuse_a_rebuild() {
    let sideboard = owned(LEGACY_JESKAI_CONTROL_SIDEBOARD);
    let start = StartGame {
        sideboards: vec![sideboard.clone(), sideboard],
        ..control(5)
    };
    let (game, _) = played_from(&start);
    let rebuilt = rebuild_each_board(&game).len();
    assert!(rebuilt >= 10, "{rebuilt}");
}

#[test]
fn an_impossible_answer_resumes_at_its_turn_s_beginning() {
    let (game, _) = played(3);
    let (file, board) = broken(game.replay(), |c| c.turn >= 4 && c.lingering.is_none())
        .expect("a turn with a land or a spell");
    let (mut again, view) = Game::from_replay(&CARDS, &file, SESSION).unwrap();
    assert_eq!(view.turn.number, board.turn);
    assert_eq!(again.replay().from.as_deref(), Some(&board));
    assert_eq!(first_board(&again), &board);
    // The rebuilt game plays on, and its save replays from where it was rebuilt.
    again.set_stand_in("random").unwrap();
    let mut last = view;
    for _ in 0..40 {
        while let Some(view) = again.next_view() {
            last = view;
        }
        if matches!(last.status, Status::Over { .. }) {
            break;
        }
        again.answer_by_stand_in();
    }
    while let Some(view) = again.next_view() {
        last = view;
    }
    let (resumed, replayed) = Game::from_replay(&CARDS, again.replay(), SESSION).unwrap();
    assert_eq!(replayed, last);
    assert_eq!(resumed.replay().from.as_deref(), Some(&board));
}

#[test]
fn a_board_the_replay_does_not_reach_is_rebuilt_from_the_record() {
    let (game, _) = played(3);
    let mut file = game.replay().clone();
    let (at, board) = checkpoints(&file)
        .into_iter()
        .find(|(_, c)| c.turn >= 4 && c.lingering.is_none())
        .map(|(at, c)| (at, c.clone()))
        .unwrap();
    let mut changed = board;
    changed.players[1].life -= 1;
    file.log[at] = Entry::Checkpoint(Box::new(changed.clone()));
    let (again, view) = Game::from_replay(&CARDS, &file, SESSION).unwrap();
    assert_eq!(view.turn.number, changed.turn);
    assert_eq!(first_board(&again), &changed);
}

/// A save written before checkpoints said that a control of a player was waiting replays, says
/// so from then on, and is not rebuilt from such a board.
#[test]
fn an_old_save_with_a_waiting_mindslaver_still_loads() {
    let (game, turn) = crate::rewind::slaved();
    let mut old = game.replay().clone();
    for entry in &mut old.log {
        if let Entry::Checkpoint(c) = entry
            && (c.lingering.as_deref()).is_some_and(|words| words.starts_with("a waiting control"))
        {
            c.lingering = None;
        }
    }
    assert_ne!(&old, game.replay(), "the game recorded no waiting control");
    let (loaded, _) = Game::from_replay(&CARDS, &old, SESSION).unwrap();
    assert_eq!(checkpoints(loaded.replay()), checkpoints(game.replay()));

    let (file, board) = broken(&old, |c| c.turn == turn).expect("a play in the turn");
    assert_eq!(board.lingering, None);
    let Err(SessionError::BadReplay { reason }) = Game::from_replay(&CARDS, &file, SESSION) else {
        panic!("the broken record replayed");
    };
    let reason = english(&reason);
    assert!(reason.contains("a waiting control of player"), "{reason}");
}

#[test]
fn a_lingering_effect_refuses_a_rebuild() {
    let (file, board) = (0..20)
        .find_map(|seed| broken(played(seed).0.replay(), |c| c.lingering.is_some()))
        .expect("a game with something lasting past a turn's beginning");
    let lingering = board.lingering.unwrap();
    let Err(SessionError::BadReplay { reason }) = Game::from_replay(&CARDS, &file, SESSION) else {
        panic!("the broken record replayed");
    };
    let reason = english(&reason);
    assert!(reason.contains("No Such Card"), "{reason}");
    assert!(
        reason.contains(&format!("no rebuild from turn {}'s beginning", board.turn)),
        "{reason}"
    );
    assert!(reason.contains(&lingering), "{reason}");
}

#[test]
fn class_levels_solved_cases_and_monstrous_creatures_survive_checkpoint_recovery() {
    use vellum_cards::names::{CASE_OF_THE_CRIMSON_PULSE, FLEECEMANE_LION, ISLAND, WIZARD_CLASS};
    use vellum_engine::event::Sink;
    use vellum_engine::profile::Profile;
    use vellum_engine::state::{Memo, ObjectMarks, Zone, ZoneKey};
    use vellum_engine::zone::Place;
    use vellum_engine::{Format, GameTable, Slot, State};

    let decks: [&Decklist; 2] = [
        &[
            (1, WIZARD_CLASS),
            (1, CASE_OF_THE_CRIMSON_PULSE),
            (1, FLEECEMANE_LION),
            (8, ISLAND),
        ],
        &[(10, ISLAND)],
    ];
    let table = GameTable::new(Format::CONSTRUCTED, &CARDS, decks).unwrap();
    let mut initial: State = State::deal(&table, 5, Profile::EXACT).unwrap();
    initial.board().begin_before_turn(3, Seat::P0);
    let mut sink = Sink::off();
    for (name, memo) in [
        (WIZARD_CLASS, Memo::ClassLevel(3)),
        (CASE_OF_THE_CRIMSON_PULSE, Memo::Solved),
        (FLEECEMANE_LION, Memo::Monstrous),
        (ISLAND, Memo::Marks(ObjectMarks::SKIPS_NEXT_UNTAP)),
    ] {
        let library = initial.zone(ZoneKey::Of(Seat::P0, Zone::Library));
        let slot = Slot::all()
            .find(|&slot| library.contains(slot) && initial.definition_name(&table, slot) == name)
            .unwrap();
        initial
            .move_object(&mut sink, slot, Zone::Battlefield, Place::Top)
            .unwrap();
        initial.remember(slot, memo).unwrap();
    }

    let saved = Checkpoint::of(&table, &initial);
    let serialized = serde_json::to_string(&saved).unwrap();
    let loaded: Checkpoint = serde_json::from_str(&serialized).unwrap();
    let mut recovered = State::<vellum_engine::Small>::deal(&table, 5, Profile::EXACT).unwrap();
    loaded.arrange(&table, &mut recovered, 5).unwrap();

    let captured = Checkpoint::of(&table, &recovered);
    assert_eq!(captured.battlefield, saved.battlefield);
    assert_eq!(captured.battlefield[0].class_level, Some(3));
    assert!(captured.battlefield[1].solved);
    assert!(captured.battlefield[2].monstrous);
}

/// A permanent that two players exerted stays exerted by both after a recovery (see CR 701.43a).
#[test]
fn both_players_exertions_of_a_permanent_survive_checkpoint_recovery() {
    use vellum_cards::names::{ISLAND, OASIS_RITUALIST};
    use vellum_engine::event::Sink;
    use vellum_engine::profile::Profile;
    use vellum_engine::state::{Zone, ZoneKey};
    use vellum_engine::zone::Place;
    use vellum_engine::{Format, GameTable, PlayerSet, Slot, State};

    let decks: [&Decklist; 2] = [&[(1, OASIS_RITUALIST), (8, ISLAND)], &[(9, ISLAND)]];
    let table = GameTable::new(Format::CONSTRUCTED, &CARDS, decks).unwrap();
    let mut initial: State = State::deal(&table, 5, Profile::EXACT).unwrap();
    initial.board().begin_before_turn(3, Seat::P0);
    let library = initial.zone(ZoneKey::Of(Seat::P0, Zone::Library));
    let slot = Slot::all()
        .find(|&slot| {
            library.contains(slot) && initial.definition_name(&table, slot) == OASIS_RITUALIST
        })
        .unwrap();
    initial
        .move_object(&mut Sink::off(), slot, Zone::Battlefield, Place::Top)
        .unwrap();
    for player in [Seat::P1, Seat::P0] {
        initial.exert(slot, player).unwrap();
    }

    let saved = Checkpoint::of(&table, &initial);
    let serialized = serde_json::to_string(&saved).unwrap();
    let loaded: Checkpoint = serde_json::from_str(&serialized).unwrap();
    let mut recovered = State::<vellum_engine::Small>::deal(&table, 5, Profile::EXACT).unwrap();
    loaded.arrange(&table, &mut recovered, 5).unwrap();

    let permanent = recovered.battlefield()[0];
    assert_eq!(
        recovered.exerters(permanent),
        PlayerSet::of([Seat::P0, Seat::P1])
    );
    assert_eq!(
        Checkpoint::of(&table, &recovered).battlefield,
        saved.battlefield
    );
}

/// An Ooze that one of two Gutter Grimes created counts the slime counters on that one after a
/// recovery too (see CR 201.5a).
#[test]
fn a_token_names_its_creator_after_checkpoint_recovery() {
    use vellum_cards::names::{GUTTER_GRIME, ISLAND};
    use vellum_engine::card::FaceIx;
    use vellum_engine::memos::Link;
    use vellum_engine::profile::Profile;
    use vellum_engine::state::{Memo, Zone};
    use vellum_engine::{Format, GameTable, Small, State};

    let decks: [&Decklist; 2] = [&[(2, GUTTER_GRIME), (8, ISLAND)], &[(10, ISLAND)]];
    let table = GameTable::new(Format::CONSTRUCTED, &CARDS, decks).unwrap();
    let ooze = (CARDS.get(GUTTER_GRIME).unwrap().tokens.first())
        .and_then(|token| table.index_of(token))
        .unwrap();
    let mut initial = State::<Small>::deal(&table, 5, Profile::EXACT).unwrap();
    initial.board().begin_before_turn(3, Seat::P0);
    let grimes: Vec<_> = (initial.library(Seat::P0).iter().copied())
        .filter(|&slot| initial.definition_name(&table, slot) == GUTTER_GRIME)
        .collect();
    for &grime in &grimes {
        initial.board().place(grime, Zone::Battlefield).unwrap();
    }
    let token = (initial.board())
        .place_token(Seat::P0, ooze, FaceIx::FRONT, &[])
        .unwrap();
    let creator = Memo::CreatedBy(Link::to(initial.object_ref(grimes[1])));
    initial.remember(token, creator).unwrap();

    let saved = Checkpoint::of(&table, &initial);
    assert_eq!(saved.battlefield[2].created_by, Some(1));
    let serialized = serde_json::to_string(&saved).unwrap();
    let loaded: Checkpoint = serde_json::from_str(&serialized).unwrap();
    let mut recovered = State::<Small>::deal(&table, 5, Profile::EXACT).unwrap();
    loaded.arrange(&table, &mut recovered, 5).unwrap();
    let [_, second, token] = recovered.battlefield()[..] else {
        panic!("two enchantments and a token");
    };
    assert_eq!(recovered.created_by(token), Some(second));
}

/// A copy of a face-down permanent has no name, and what it is depends on how the original was put
/// face down: a 2/2, a 2/2 with ward, a 5/5 artifact, a Cyberman artifact, a Horror or a 3/3 with
/// two abilities. A game that holds all six definitions restores each copy as itself.
#[test]
fn copies_of_differently_face_down_permanents_survive_checkpoint_recovery() {
    use vellum_cards::names::{
        CYBERSHIP, ILLITHID_HARVESTER, ISLAND, MAGAR_OF_THE_MAGIC_STRINGS, RANSOM_NOTE,
        TEZZERET_CRUEL_MACHINIST,
    };
    use vellum_engine::card::FaceIx;
    use vellum_engine::profile::Profile;
    use vellum_engine::{Format, GameTable, Small, State};

    let decks: [&Decklist; 2] = [
        &[
            (1, TEZZERET_CRUEL_MACHINIST),
            (1, RANSOM_NOTE),
            (1, CYBERSHIP),
            (1, ILLITHID_HARVESTER),
            (1, MAGAR_OF_THE_MAGIC_STRINGS),
            (5, ISLAND),
        ],
        &[(10, ISLAND)],
    ];
    let table = GameTable::new(Format::CONSTRUCTED, &CARDS, decks).unwrap();
    let copies = [
        table.face_down_copy::<Small>(),
        table.face_down_ward::<Small>(),
        table.face_down_artifact::<Small>(),
        table.face_down_typed::<Small>(0),
        table.face_down_typed::<Small>(1),
        table.face_down_spec::<Small>(0),
    ];
    let mut initial = State::<Small>::deal(&table, 5, Profile::EXACT).unwrap();
    initial.board().begin_before_turn(3, Seat::P0);
    for card in copies {
        initial
            .board()
            .place_token(Seat::P0, card, FaceIx::FRONT, &[])
            .unwrap();
    }
    let saved = Checkpoint::of(&table, &initial);
    let mut recovered = State::<Small>::deal(&table, 5, Profile::EXACT).unwrap();
    saved.arrange(&table, &mut recovered, 5).unwrap();
    let restored: Vec<_> = (recovered.battlefield().iter())
        .map(|&slot| recovered.definition(slot).record(&table).0)
        .collect();
    assert_eq!(restored, copies);
}

/// A rebuilt game keeps the name noted for a face-down creature, which casts copies of that card.
#[test]
fn a_noted_card_name_survives_checkpoint_recovery() {
    use vellum_cards::names::{ISLAND, LIGHTNING_BOLT, MAGAR_OF_THE_MAGIC_STRINGS};
    use vellum_engine::card::FaceIx;
    use vellum_engine::profile::Profile;
    use vellum_engine::state::{Memo, Zone};
    use vellum_engine::{Format, GameTable, State};

    let decks: [&Decklist; 2] = [
        &[
            (1, MAGAR_OF_THE_MAGIC_STRINGS),
            (1, LIGHTNING_BOLT),
            (8, ISLAND),
        ],
        &[(10, ISLAND)],
    ];
    let table = GameTable::new(Format::CONSTRUCTED, &CARDS, decks).unwrap();
    let mut initial: State = State::deal(&table, 5, Profile::EXACT).unwrap();
    initial.board().begin_before_turn(3, Seat::P0);
    let bolt = (initial.library(Seat::P0).iter().copied())
        .find(|&slot| table.def(initial.card_really_is(slot)).name == LIGHTNING_BOLT)
        .unwrap();
    let card = initial.card_really_is(bolt);
    initial.board().place(bolt, Zone::Battlefield).unwrap();
    initial.board().set_face(bolt, FaceIx::DOWN_NOTED_NAME);
    for memo in [Memo::TurnedFaceDown, Memo::NotedCardName(card)] {
        initial.board().remember(bolt, memo).unwrap();
    }
    let saved = Checkpoint::of(&table, &initial);
    let mut recovered: State = State::deal(&table, 5, Profile::EXACT).unwrap();
    saved.arrange(&table, &mut recovered, 5).unwrap();
    let &[creature] = recovered.battlefield().iter().as_slice() else {
        panic!("one permanent");
    };
    assert_eq!(recovered.object(creature).face(), FaceIx::DOWN_NOTED_NAME);
    assert_eq!(recovered.noted_card(creature), Some(card));
}

/// Deep-Cavern Bat exiled a card from a hand, so a rebuilt game returns it there and not to the
/// battlefield (see CR 610.3).
#[test]
fn a_card_exiled_from_a_hand_until_a_permanent_leaves_returns_there_after_recovery() {
    use vellum_cards::names::{DEEP_CAVERN_BAT, GRIZZLY_BEARS, ISLAND};
    use vellum_engine::event::Sink;
    use vellum_engine::profile::Profile;
    use vellum_engine::state::{Link, Memo, ObjectMarks, Zone, ZoneKey};
    use vellum_engine::zone::Place;
    use vellum_engine::{Format, GameTable, Slot, State};

    let decks: [&Decklist; 2] = [
        &[(1, DEEP_CAVERN_BAT), (9, ISLAND)],
        &[(1, GRIZZLY_BEARS), (9, ISLAND)],
    ];
    let table = GameTable::new(Format::CONSTRUCTED, &CARDS, decks).unwrap();
    let mut initial: State = State::deal(&table, 5, Profile::EXACT).unwrap();
    initial.board().begin_before_turn(3, Seat::P0);
    let mut sink = Sink::off();
    let [bat, bear] = [
        (Seat::P0, DEEP_CAVERN_BAT, Zone::Battlefield),
        (Seat::P1, GRIZZLY_BEARS, Zone::Exile),
    ]
    .map(|(player, name, zone)| {
        let library = initial.zone(ZoneKey::Of(player, Zone::Library));
        let slot = Slot::all()
            .find(|&slot| library.contains(slot) && initial.definition_name(&table, slot) == name)
            .unwrap();
        initial
            .move_object(&mut sink, slot, zone, Place::Top)
            .unwrap();
        slot
    });
    let until = Memo::ExiledUntil(Link::to(initial.object_ref(bat)));
    initial.remember(bear, until).unwrap();

    for mark in [
        ObjectMarks::RETURNS_TO_HAND,
        ObjectMarks::RETURNS_TO_GRAVEYARD,
    ] {
        let mut marked = initial;
        marked.mark(bear, mark).unwrap();
        let saved = Checkpoint::of(&table, &marked);
        let serialized = serde_json::to_string(&saved).unwrap();
        let loaded: Checkpoint = serde_json::from_str(&serialized).unwrap();
        let mut recovered = State::<vellum_engine::Small>::deal(&table, 5, Profile::EXACT).unwrap();
        loaded.arrange(&table, &mut recovered, 5).unwrap();

        let exiled = recovered.zone(ZoneKey::Of(Seat::P1, Zone::Exile));
        assert_eq!(exiled.count(), 1);
        assert_eq!(recovered.marked(mark), exiled);
    }
}

#[test]
fn arrange_preserves_more_than_255_player_counters_on_large_state() {
    use vellum_engine::state::CounterKind;
    use vellum_engine::{Format, GameTable, Large, Profile, Small, State};

    let table = GameTable::new(Format::CONSTRUCTED, &CARDS, [test_deck(0).list; 2]).unwrap();
    let mut initial: State<Large> = State::<Small>::deal(&table, 5, Profile::EXACT)
        .unwrap()
        .widen();
    initial
        .add_player_counters(Seat::P0, CounterKind::Energy, 300)
        .unwrap();

    let mut saved = Checkpoint::of(&table, &initial);
    saved.turn = 1;
    let serialized = serde_json::to_string(&saved).unwrap();
    let loaded: Checkpoint = serde_json::from_str(&serialized).unwrap();
    let mut recovered: State<Large> = State::<Small>::deal(&table, 5, Profile::EXACT)
        .unwrap()
        .widen();
    loaded.arrange(&table, &mut recovered, 5).unwrap();

    let energy: Vec<_> = recovered.player_counters(Seat::P0).collect();
    assert_eq!(energy, vec![(CounterKind::Energy, 300)]);
}

#[test]
fn a_commander_off_the_command_zone_keeps_its_casts_and_damage_after_recovery() {
    use vellum_cards::decks::named;
    use vellum_engine::state::Zone;
    use vellum_engine::{Format, GameTable, Large, Profile, State};

    let decks = ["commander-adeline", "commander-reki"].map(|key| named(key).unwrap());
    let leaders = decks.map(|d| [(1, d.commanders[0])]);
    let table = GameTable::with_commanders(
        Format::commander(),
        &CARDS,
        &decks.map(|d| d.list),
        &[&leaders[0], &leaders[1]],
        &[],
    )
    .unwrap();
    let mut initial = State::<Large>::deal(&table, 5, Profile::EXACT).unwrap();
    let commander = initial.commanders_of(Seat::P0).sole().unwrap();
    initial.board().place(commander, Zone::Battlefield).unwrap();
    initial.set_commander_casts(commander, 2);
    initial.set_commander_damage(Seat::P1, commander, 5);

    let mut saved = Checkpoint::of(&table, &initial);
    saved.turn = 1;
    let serialized = serde_json::to_string(&saved).unwrap();
    let loaded: Checkpoint = serde_json::from_str(&serialized).unwrap();
    let mut recovered = State::<Large>::deal(&table, 5, Profile::EXACT).unwrap();
    loaded.arrange(&table, &mut recovered, 5).unwrap();

    let commander = recovered.commanders_of(Seat::P0).sole().unwrap();
    assert!(recovered.battlefield().contains(&commander));
    assert!(!recovered.in_command_zone(commander));
    assert_eq!(recovered.casts(commander), 2);
    assert_eq!(recovered.commander_damage(Seat::P1, commander), 5);
}
