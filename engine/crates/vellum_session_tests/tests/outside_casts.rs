//! A save, a rewind and an undo in the middle of the casts that an effect lets a player make from
//! outside the game, one after another as it resolves (Spawnsire of Ulamog). The cards are objects
//! only while the ability resolves, so each replay has to make them again.

use crate::common::english;
use vellum_cards::{CARDS, names};
use vellum_engine::edit::Edit;
use vellum_engine::ids::SlotId as _;
use vellum_engine::state::{TurnStep, Zone, ZoneKey};
use vellum_engine::{LargeSlot, Seat};
use vellum_session::{
    CandidateIndex, Format, Game, SessionId, StartGame, Status, StopsSetting, migrate,
};

const SESSION: SessionId = SessionId(1);
const CRUSHER: &str = names::ULAMOGS_CRUSHER;

/// The human's first main phase, with Spawnsire of Ulamog and the mana for its last ability on the
/// battlefield, and two Crushers and a card of no Eldrazi in the sideboard.
fn game() -> Game {
    let deck = vec![
        (40, names::ISLAND.to_owned()),
        (4, names::SPAWNSIRE_OF_ULAMOG.to_owned()),
    ];
    let outside = vec![
        (2, CRUSHER.to_owned()),
        (1, names::GRIZZLY_BEARS.to_owned()),
    ];
    let start = StartGame {
        seed: 1,
        format: Format::CONSTRUCTED,
        decks: vec![deck.clone(), deck],
        humans: vec![Seat::P0],
        agents: StartGame::others(2, &[Seat::P0], "random"),
        stops: StopsSetting::EXACT,
        sideboards: vec![outside, Vec::new()],
        ante: false,
    };
    let mut game = Game::new(&CARDS, &start, SESSION).unwrap();
    play_on(&mut game);
    while game.state().turn().active() != Seat::P0
        || game.state().turn().step() != TurnStep::PrecombatMain
    {
        choose(&mut game, 0);
    }
    for (name, count) in [(names::SPAWNSIRE_OF_ULAMOG, 1), (names::ISLAND, 20)] {
        let state = game.state();
        let cards = state.zone(ZoneKey::Of(Seat::P0, Zone::Library))
            | state.zone(ZoneKey::Of(Seat::P0, Zone::Hand));
        let cards: Vec<LargeSlot> = cards
            .sorted(|slot| (slot.index(), slot))
            .into_iter()
            .filter(|&(_, slot)| state.definition_name(game.table(), slot) == name)
            .map(|(_, slot)| slot.to().unwrap())
            .take(count)
            .collect();
        assert_eq!(cards.len(), count, "{name}");
        for object in cards {
            let edit = Edit::Move {
                object,
                zone: Zone::Battlefield,
                position: None,
            };
            game.edit(edit, false).unwrap();
        }
    }
    play_on(&mut game);
    game
}

fn play_on(game: &mut Game) {
    while game.next_view().is_some() {}
}

fn choose(game: &mut Game, index: usize) {
    let open = game.open().expect("an open decision");
    let index = CandidateIndex(u16::try_from(index).unwrap());
    let answer = open.answer(open.id(), index).unwrap();
    game.choose(answer);
    play_on(game);
}

fn labels(game: &mut Game) -> Vec<String> {
    let view = game.view();
    let Status::Deciding { decision } = &view.status else {
        panic!("{:?}", view.status);
    };
    (decision.candidates.iter())
        .map(|c| english(&c.label))
        .collect()
}

/// Whether the open decision offers a Crusher from outside the game.
fn offers_a_crusher(game: &mut Game) -> Option<usize> {
    let cast = format!("Cast {CRUSHER}");
    labels(game).iter().position(|l| l.contains(&cast))
}

fn crushers_on_the_stack(game: &Game) -> usize {
    let state = game.state();
    (state
        .zone(ZoneKey::Stack)
        .sorted(|slot| (slot.index(), slot))
        .into_iter())
    .filter(|&(_, slot)| state.definition_name(game.table(), slot) == CRUSHER)
    .count()
}

/// [`game`] with the ability resolving and one Crusher cast, as the second is offered.
fn between_the_casts() -> Game {
    let mut game = game();
    let options = labels(&mut game);
    let ability = (options.iter())
        .position(|l| l.contains("{20}"))
        .unwrap_or_else(|| panic!("the ability is not offered in {options:?}"));
    choose(&mut game, ability);
    for _ in 0..40 {
        if let Some(cast) = offers_a_crusher(&mut game) {
            choose(&mut game, cast);
            assert!(offers_a_crusher(&mut game).is_some(), "the second");
            return game;
        }
        choose(&mut game, 0);
    }
    panic!("nothing was offered: {:?}", labels(&mut game));
}

/// The save is read back from its bytes, as a game resumed after the app closed is.
#[test]
fn a_save_between_the_casts_replays_and_plays_on() {
    let game = between_the_casts();
    let bytes = game.replay().to_bytes().unwrap();
    let saved = migrate::to_current(serde_json::from_slice(&bytes).unwrap(), &CARDS).unwrap();
    let (mut again, _) = Game::replay_exactly(&CARDS, &saved, SESSION).unwrap();
    assert_eq!(again.state_hash(), game.state_hash());
    let second = offers_a_crusher(&mut again).expect("the second is offered still");
    choose(&mut again, second);
    assert_eq!(crushers_on_the_stack(&again), 2);
    let left = again.state().offered_sideboard(Seat::P0);
    assert!(left.is_empty(), "the Bears are offered to nobody");
}

#[test]
fn an_undo_between_the_casts_offers_the_first_again() {
    let mut game = between_the_casts();
    game.undo().unwrap();
    play_on(&mut game);
    let first = offers_a_crusher(&mut game).expect("the first is offered again");
    choose(&mut game, first);
    let second = offers_a_crusher(&mut game).expect("the second is offered still");
    choose(&mut game, second);
    assert_eq!(crushers_on_the_stack(&game), 2);
    assert_eq!(offers_a_crusher(&mut game), None, "there are two");
}
