//! Shortcuts: what the human is offered at their priority, and what a run does, saves
//! and takes back. One function per shortcut of `vellum_cards::SHORTCUTS` plays it to its outcome.
//! How the other players answer a proposal, and what it chooses, is in `proposals`, and how
//! human seats answer one, withdraw one and see an agent's, in `responses`.

mod proposals;
mod responses;

use std::collections::BTreeMap;

use vellum_cards::names::{
    ACERERAK_THE_ARCHLICH, ALUREN, EXQUISITE_BLOOD, FOREST, GRIM_MONOLITH, HELIOD_SUN_CROWNED,
    ISLAND, KIKI_JIKI_MIRROR_BREAKER, MEMNITE, MOUNTAIN, NATURALIZE, OMNISCIENCE, PESTERMITE,
    PLAINS, POWER_ARTIFACT, SANGUINE_BOND, SOUL_WARDEN, SPLINTER_TWIN, WALKING_BALLISTA,
};
use vellum_cards::{CARDS, SHORTCUTS};
use vellum_engine::card::{Purpose, ShortcutDef};
use vellum_engine::state::CounterKind;
use vellum_engine::{Seat, TurnStep};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_search::{Budget, GameAgent};
use vellum_session::checkpoint::Checkpoint;
use vellum_session::ipc::ProposeRequest;
use vellum_session::protocol::{
    Candidate, DecisionView, Kind, OutcomeView, ShortcutOffer, ShortcutRun, Side, ZoneName,
};
use vellum_session::replay::Entry;
use vellum_session::{
    CandidateIndex, Game, PlayerView, Prepared, ReplayFile, SessionId, Status, StopsSetting,
};

use crate::play::{Casts, to_human};

const SESSION: SessionId = SessionId(1);

/// Acererak in the human's hand with `enabler` on their battlefield, and `library` cards in
/// their library, as their turn begins, against an opponent at 20 life.
fn acererak(enabler: &'static str, library: usize) -> Scenario {
    let lands: &'static [&'static str] = &[ISLAND; 40];
    let battlefield: &'static [&'static str] = Box::leak(Box::new([enabler]));
    Scenario::new("Acererak with a free-cast enabler")
        .at(3, P0, TurnStep::Upkeep)
        .battlefield(P0, battlefield)
        .hand(P0, &[ACERERAK_THE_ARCHLICH])
        .library(P0, &lands[..library])
        .library(P1, &[ISLAND; 5])
}

/// `scenario` as a recorded game rebuilt from its position, which a save replays, played to
/// the human's priority in their main phase, with the shortcuts of `SHORTCUTS` offered. The
/// opponent is the random agent, whose only candidate in these positions is to pass.
fn recorded(scenario: &Scenario) -> (Game, PlayerView) {
    recorded_until(scenario, |view| {
        let d = decision(view);
        !d.shortcuts.is_empty()
            || d.candidates
                .iter()
                .any(|c| matches!(c.option, Candidate::Cast { .. }))
    })
}

/// [`recorded`], played on until `ready` holds of the human's view.
fn recorded_until(scenario: &Scenario, ready: impl Fn(&PlayerView) -> bool) -> (Game, PlayerView) {
    recorded_with(scenario, &[0], ready)
}

/// [`recorded_until`], with human seats `humans`, the first the one whose view is kept, and
/// the random agent in each other seat.
fn recorded_with(
    scenario: &Scenario,
    humans: &[u8],
    ready: impl Fn(&PlayerView) -> bool,
) -> (Game, PlayerView) {
    recorded_among(scenario, humans, SHORTCUTS, ready)
}

/// [`recorded_with`], offering the shortcuts of `shortcuts`, in a game of as many seats as
/// `scenario` has players.
pub(crate) fn recorded_among(
    scenario: &Scenario,
    humans: &[u8],
    shortcuts: &'static [&'static ShortcutDef],
    ready: impl Fn(&PlayerView) -> bool,
) -> (Game, PlayerView) {
    // A game of more than two starts in `Large`, which alone seats them.
    let (checkpoint, seats, table) = vellum_scenario::with_layout(
        &CARDS,
        scenario,
        vellum_scenario::Slots::Dealt,
        (),
        |table, state, ()| {
            let seats = state.players_in_turn_order_from(Seat::P0, state.seated());
            let seats: Vec<Seat> = seats.collect();
            Ok((Checkpoint::of(&table, &state), seats, table))
        },
        |table, state, ()| {
            let seats = state.players_in_turn_order_from(Seat::P0, state.seated());
            let seats: Vec<Seat> = seats.collect();
            Ok((Checkpoint::of(&table, &state), seats, table))
        },
    )
    .unwrap();
    let decks: Vec<Vec<(u8, String)>> = (seats.iter())
        .map(|&p| {
            let mut cards = BTreeMap::new();
            for c in table.deck::<vellum_engine::LargeCardIx>(p) {
                *cards.entry(table.def(c).name.to_owned()).or_insert(0u8) += 1;
            }
            cards.into_iter().map(|(n, c)| (c, n)).collect()
        })
        .collect();
    let file = ReplayFile {
        match_game: None,
        format_version: vellum_session::replay::FORMAT_VERSION,
        legacy_waterbend: false,
        legacy_waterbend_mana: false,
        seed: 1,
        format: vellum_session::Format::CONSTRUCTED,
        decks,
        sideboards: Vec::new(),
        supplements: Vec::new(),
        humans: humans.to_vec(),
        agents: (seats.iter().map(|seat| seat.get()))
            .filter(|seat| !humans.contains(seat))
            .map(|seat| (seat, "random".to_owned()))
            .collect(),
        // Exact stops stop the replay of the empty record at the upkeep, before the draw it
        // has no card for: the game plays live from there.
        stops: StopsSetting::EXACT,
        chooser: None,
        carried_chooser: false,
        from: Some(Box::new(checkpoint)),
        log: vec![],
        commit: None,
        stalls: Vec::new(),
        setup: Vec::new(),
        mode_id: vellum_protocol::CONSTRUCTED_MODE.to_owned(),
        modules: Vec::new(),
        edited: false,
        ended: false,
        ante: false,
    };
    let (mut game, mut view) =
        Game::from_replay_with_shortcuts(&CARDS, &file, SESSION, Budget::DEFAULT, shortcuts)
            .unwrap();
    view = to_human_or(&mut game, view);
    // On from the turn's beginning to the human's priority where the shortcut can be started,
    // each other human seat passing.
    loop {
        let open = game.open().expect("a human decides");
        if open.decider() == Some(Seat::P0) && ready(&view) {
            return (game, view);
        }
        game.choose(open.answer(open.id(), CandidateIndex(0)).unwrap());
        view = to_human_or(&mut game, view);
    }
}

/// `scenario`'s position played from the human's first decision, against `opponent`, with the
/// shortcuts of `SHORTCUTS` offered.
fn prepared(scenario: &Scenario, opponent: Box<dyn GameAgent + Send>) -> (Game, PlayerView) {
    let (table, state) = vellum_scenario::position(&CARDS, scenario).unwrap();
    let random = vellum_search::agent("random").unwrap();
    let mut game = Game::prepared(
        Prepared {
            rolls: Vec::new(),
            agents: Prepared::across(Seat::P0, opponent),
            stand_in: (random.new)(&table, 2, Budget::DEFAULT),
            hand_over: None,
            scripted: false,
            table,
            state,
            human: Seat::P0,
            stops: StopsSetting::SMART,
        },
        SESSION,
    );
    game.keep_shortcuts(SHORTCUTS);
    let view = to_human(&mut game);
    (game, view)
}

/// The view to play on from: the latest the game drew, if it drew any.
fn to_human_or(game: &mut Game, before: PlayerView) -> PlayerView {
    let mut last = None;
    while let Some(view) = game.next_view() {
        last = Some(view);
    }
    last.unwrap_or(before)
}

fn decision(view: &PlayerView) -> &DecisionView {
    match &view.status {
        Status::Deciding { decision } => decision,
        status => panic!("no decision is open: {status:?}"),
    }
}

/// The offer of the Acererak shortcut in `view`, if it has one.
fn offer(view: &PlayerView) -> Option<&ShortcutOffer> {
    offer_of(view, ACERERAK_THE_ARCHLICH)
}

/// The offer in `view` of the shortcut that repeats `card`, if it has one.
fn offer_of<'a>(view: &'a PlayerView, card: &str) -> Option<&'a ShortcutOffer> {
    (decision(view).shortcuts.iter()).find(|o| o.card == card)
}

/// Starts the offer of `view` and plays the run on to where the human decides again or the
/// game ends.
fn start(game: &mut Game, view: &PlayerView) -> PlayerView {
    let offer = offer(view).expect("the shortcut is offered").offer;
    propose(game, view, offer, 0);
    to_human_or(game, view.clone())
}

/// The proposal of shortcut `offer` at the open decision of `view`, for `count` iterations,
/// each option at its default.
fn proposal(view: &PlayerView, offer: u16, count: u32) -> ProposeRequest {
    ProposeRequest {
        decision: decision(view).id,
        offer,
        count,
        picks: Vec::new(),
        opponent: None,
    }
}

/// Proposes shortcut `offer` at the open decision of `view` for `count` iterations.
fn propose(game: &mut Game, view: &PlayerView, offer: u16, count: u32) {
    game.propose(&proposal(view, offer, count)).unwrap();
}

fn life(view: &PlayerView, side: Side) -> i64 {
    view.players.at(side).life
}

fn shortcut_entries(game: &Game) -> Vec<&vellum_session::save::ShortcutEntry> {
    (game.replay().log.iter())
        .filter_map(|e| match e {
            Entry::Shortcut(run) => Some(run),
            _ => None,
        })
        .collect()
}

/// Acererak and Aluren drain the opponent from 20 life in one run, which the choice log
/// records as one entry, and a save of the game replays to the same end.
#[test]
fn acererak_with_aluren_is_offered_and_wins() {
    let (mut game, view) = recorded(&acererak(ALUREN, 30));
    assert_eq!(
        offer(&view).map(|o| o.outcome),
        Some(ShortcutRun::Win),
        "{:?}",
        decision(&view).shortcuts
    );
    let logged = game.replay().log.len();
    let end = start(&mut game, &view);
    let Status::Over {
        outcome: OutcomeView::Win { winner, .. },
    } = end.status
    else {
        panic!("the run ends the game: {:?}", end.status);
    };
    assert_eq!(winner, Side::YOU);
    assert!(life(&end, Side::OPPONENT) <= 0);
    // The run is one entry, the rest of the log after it only what chance produced and the
    // opponent's answers in the first iteration.
    let runs = shortcut_entries(&game);
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].count, None);
    assert!(runs[0].ran >= 19, "{:?}", runs[0]);
    assert!(matches!(game.replay().log[logged], Entry::Shortcut(_)));
    let human_answers = game.replay().log[logged..]
        .iter()
        .filter(|e| matches!(e, Entry::Choice(c) if c.what.as_ref().is_some_and(|w| w.player == 0)))
        .count();
    assert_eq!(human_answers, 0);
    // The log names the run once.
    let loops = (end.events.iter())
        .filter(|e| matches!(e, vellum_session::protocol::GameEvent::Loop { .. }))
        .count();
    assert_eq!(loops, 1);

    // The save replays the run to the same end, and through a round trip of its file.
    let bytes = game.replay().to_bytes().unwrap();
    let file: ReplayFile =
        vellum_session::migrate::to_current(serde_json::from_slice(&bytes).unwrap(), &CARDS)
            .unwrap();
    let (again, reloaded) =
        Game::replay_exactly_with_shortcuts(&CARDS, &file, SESSION, SHORTCUTS).unwrap();
    assert_eq!(reloaded.status, end.status);
    assert_eq!(reloaded.players, end.players);
    assert_eq!(again.state_hash(), game.state_hash());
}

/// Omniscience casts Acererak for free as Aluren does, so the shortcut needs no named enabler.
#[test]
fn acererak_with_omniscience_is_offered() {
    let (_, view) = recorded(&acererak(OMNISCIENCE, 30));
    assert_eq!(offer(&view).map(|o| o.outcome), Some(ShortcutRun::Win));
}

/// With ten cards in the library, the Temple of Dumathoin draws run out before the drains
/// finish the opponent, so the trial run loses and nothing is offered.
#[test]
fn acererak_with_a_short_library_is_not_offered() {
    let (_, view) = recorded(&acererak(ALUREN, 10));
    assert_eq!(decision(&view).kind, Kind::Priority);
    assert_eq!(offer(&view), None);
}

/// An opponent who answers the first iteration with a spell of their own stops the run there,
/// and the human makes the rest of its decisions themselves. One Undo takes the whole run back
/// to the priority it began at, where the shortcut is offered again.
#[test]
fn an_opponent_who_acts_in_the_first_iteration_stops_the_run() {
    let scenario = acererak(ALUREN, 30)
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[NATURALIZE]);
    let (mut game, view) = prepared(&scenario, Box::new(Casts));
    let before = game.state_hash();
    let stopped = start(&mut game, &view);
    let zone_of = |name: &str| {
        (stopped.objects.iter())
            .find(|o| o.name.as_deref() == Some(name))
            .map(|o| o.zone)
    };
    assert_eq!(zone_of(NATURALIZE), Some(ZoneName::Graveyard));
    assert_eq!(zone_of(ALUREN), Some(ZoneName::Graveyard));
    // The human answers the rest of the iteration under way themselves.
    assert_eq!(decision(&stopped).prompt.purpose, Purpose::Dungeon);
    assert!(offer(&stopped).is_none());
    let runs = shortcut_entries(&game);
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].ran, 0);

    let back = game.undo().unwrap();
    assert_eq!(game.state_hash(), before);
    let hand = (back.objects.iter())
        .filter(|o| o.zone == ZoneName::Hand && o.name.as_deref() == Some(ACERERAK_THE_ARCHLICH))
        .count();
    assert_eq!(hand, 1);
    assert!(offer(&back).is_some());
}

/// Grim Monolith untapped in the human's main phase, with Power Artifact cast onto it, played
/// to the human's priority after it resolves. The offer is made to the same game as a save of
/// it replays.
fn monolith_with_power_artifact() -> (Game, PlayerView) {
    let scenario = Scenario::new("Grim Monolith and Power Artifact")
        .at(3, P0, TurnStep::Upkeep)
        .battlefield(P0, &[GRIM_MONOLITH, ISLAND, ISLAND])
        .hand(P0, &[POWER_ARTIFACT])
        .library(P0, &[ISLAND; 5])
        .library(P1, &[ISLAND; 5]);
    let (mut game, mut view) = recorded(&scenario);
    let on_battlefield = |view: &PlayerView| {
        (view.objects.iter())
            .any(|o| o.name.as_deref() == Some(POWER_ARTIFACT) && o.zone == ZoneName::Battlefield)
    };
    let mut steps = 0;
    while !on_battlefield(&view) {
        steps += 1;
        assert!(steps < 20, "Power Artifact never resolves");
        let d = decision(&view);
        let cast = (d.candidates.iter())
            .position(|c| matches!(c.option, Candidate::Cast { .. }))
            .filter(|_| d.kind == Kind::Priority && view.stack.is_empty());
        let index = cast.unwrap_or_else(|| {
            // Pass priority to resolve the spell, or answer its prompts with the first candidate.
            if d.kind == Kind::Priority {
                (d.candidates.iter())
                    .position(|c| matches!(c.option, Candidate::Pass))
                    .unwrap_or(0)
            } else {
                0
            }
        });
        let answer = game
            .answer(decision(&view).id, CandidateIndex(index as u16))
            .unwrap();
        game.choose(answer);
        view = to_human_or(&mut game, view);
    }
    (game, view)
}

/// With Power Artifact on it, Grim Monolith taps for {C}{C}{C} and untaps for {2}, a net {C}
/// each time around, which the run repeats as often as the player asks.
#[test]
fn grim_monolith_with_power_artifact_nets_one_mana_each_time() {
    let (mut game, view) = monolith_with_power_artifact();
    let found = offer_of(&view, GRIM_MONOLITH)
        .unwrap_or_else(|| panic!("the shortcut is offered: {:#?}", decision(&view).candidates));
    assert_eq!(
        found.outcome,
        ShortcutRun::Times {
            default: 100,
            max: 1_000_000
        }
    );
    let pool = |v: &PlayerView| v.players.at(Side::YOU).mana.colorless;
    let before = pool(&view);
    propose(&mut game, &view, found.offer, 10);
    let end = to_human_or(&mut game, view.clone());
    // Ten iterations leave the pool 10 larger, and the hand holds priority: the 11 colorless
    // mana is the ten the run netted and the one the last tap left over.
    assert_eq!(
        pool(&end) - before,
        10,
        "{:?}",
        end.players.at(Side::YOU).mana
    );
    assert!(matches!(end.status, Status::Deciding { .. }));
    let runs = shortcut_entries(&game);
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].count, Some(10));
    assert_eq!(runs[0].ran, 10);

    let bytes = game.replay().to_bytes().unwrap();
    let file: ReplayFile =
        vellum_session::migrate::to_current(serde_json::from_slice(&bytes).unwrap(), &CARDS)
            .unwrap();
    let (again, reloaded) =
        Game::replay_exactly_with_shortcuts(&CARDS, &file, SESSION, SHORTCUTS).unwrap();
    assert_eq!(reloaded.players, end.players);
    assert_eq!(again.state_hash(), game.state_hash());
}

/// Three hundred iterations pass the 255 that `Small`'s `u8` mana pool holds, so the game
/// switches to `Large` partway and still ends with every iteration's mana in the pool.
#[test]
fn grim_monolith_with_power_artifact_outgrows_a_small_pool() {
    let (mut game, view) = monolith_with_power_artifact();
    let offer = offer_of(&view, GRIM_MONOLITH)
        .expect("the shortcut is offered")
        .offer;
    let before = view.players.at(Side::YOU).mana.colorless;
    propose(&mut game, &view, offer, 300);
    let end = to_human_or(&mut game, view);
    assert_eq!(end.players.at(Side::YOU).mana.colorless - before, 300);
    assert_eq!(shortcut_entries(&game)[0].ran, 300);
}

/// A version 17 save reads unchanged but for its version: no older file has a shortcut's run.
#[test]
fn a_version_17_save_reads_as_version_18() {
    let v17 = serde_json::json!({ "formatVersion": 17, "seed": 1, "log": ["halt"] });
    let chain = &vellum_session::migrate::CHAIN;
    let v18 = vellum_session::migrate::upgrade(v17.clone(), &CARDS, &chain[..17]).unwrap();
    let mut expected = v17;
    expected["formatVersion"] = 18.into();
    assert_eq!(v18, expected);
}

/// A version 20 run let every other player decide in its first iteration, so it reads as
/// version 21 with each other seat, in turn order after the proposer, responding at
/// iteration 1.
#[test]
fn a_version_20_save_reads_as_version_21() {
    let run = serde_json::json!({ "seat": 1, "card": "Aluren", "pieces": [], "ran": 2 });
    let v20 = serde_json::json!({
        "formatVersion": 20,
        "seed": 1,
        "decks": [[], [], []],
        "log": ["halt", { "shortcut": run }],
    });
    let chain = &vellum_session::migrate::CHAIN;
    let v21 = vellum_session::migrate::upgrade(v20, &CARDS, &chain[..20]).unwrap();
    assert_eq!(v21["formatVersion"], 21);
    let respond_at_1 =
        |seat: u8| serde_json::json!({ "seat": seat, "response": { "respondAt": 1 } });
    assert_eq!(
        v21["log"][1]["shortcut"]["responses"],
        serde_json::json!([respond_at_1(2), respond_at_1(0)])
    );
    let entry: vellum_session::save::ShortcutEntry =
        serde_json::from_value(v21["log"][1]["shortcut"].clone()).unwrap();
    assert_eq!(entry.responses.len(), 2);
    assert!(entry.picks.is_empty() && entry.opponent.is_none());
}

/// Kiki-Jiki and Pestermite offer a run of a chosen count: five iterations leave Kiki-Jiki
/// untapped and the original Pestermite with five hasty tokens, and a save replays the run to
/// the same state.
#[test]
fn kiki_jiki_and_pestermite_make_the_chosen_number_of_copies() {
    let scenario = Scenario::new("Kiki-Jiki copies Pestermite")
        .at(3, P0, TurnStep::Upkeep)
        .battlefield(P0, &[KIKI_JIKI_MIRROR_BREAKER, PESTERMITE])
        // The pieces are also in the library so that they are in the decklist, which keeps
        // the shortcut for the game.
        .library(
            P0,
            &[KIKI_JIKI_MIRROR_BREAKER, PESTERMITE, ISLAND, ISLAND, ISLAND],
        )
        .library(P1, &[ISLAND; 5]);
    let (mut game, view) = recorded(&scenario);
    let found = (decision(&view).shortcuts.iter())
        .find(|o| o.card == KIKI_JIKI_MIRROR_BREAKER)
        .expect("the shortcut is offered");
    assert_eq!(
        found.outcome,
        ShortcutRun::Times {
            default: 1000,
            max: 1_000_000
        }
    );
    propose(&mut game, &view, found.offer, 5);
    let end = to_human_or(&mut game, view);
    let named = |name: &str| {
        (end.objects.iter())
            .filter(|o| o.zone == ZoneName::Battlefield && o.name.as_deref() == Some(name))
            .collect::<Vec<_>>()
    };
    let kiki = named(KIKI_JIKI_MIRROR_BREAKER);
    assert_eq!(kiki.len(), 1);
    assert!(!kiki[0].tapped);
    let mites = named(PESTERMITE);
    assert_eq!(mites.len(), 6);
    assert_eq!(mites.iter().filter(|o| !o.summoning_sick).count(), 6);
    assert_eq!(shortcut_entries(&game).len(), 1);

    let bytes = game.replay().to_bytes().unwrap();
    let file: ReplayFile =
        vellum_session::migrate::to_current(serde_json::from_slice(&bytes).unwrap(), &CARDS)
            .unwrap();
    let (again, reloaded) =
        Game::replay_exactly_with_shortcuts(&CARDS, &file, SESSION, SHORTCUTS).unwrap();
    assert_eq!(reloaded.players, end.players);
    assert_eq!(again.state_hash(), game.state_hash());
}

/// Splinter Twin cast by hand on Pestermite offers its shortcut, and a run of four iterations
/// leaves the original Pestermite untapped with four hasty tokens beside it.
#[test]
fn splinter_twin_and_pestermite_make_the_chosen_number_of_tokens() {
    let scenario = Scenario::new("Splinter Twin on Pestermite")
        .at(3, P0, TurnStep::Upkeep)
        .battlefield(P0, &[PESTERMITE, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SPLINTER_TWIN])
        // The pieces are also in the library so that they are in the decklist, which keeps
        // the shortcut for the game.
        .library(P0, &[SPLINTER_TWIN, PESTERMITE, ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND; 5]);
    let (mut game, mut view) = recorded(&scenario);
    assert_eq!(
        offer_of(&view, SPLINTER_TWIN),
        None,
        "Twin is not in play yet"
    );
    // Cast Twin as a player would: the cast, its target and payment, then passing until it
    // resolves.
    view = answer_with(&mut game, view, |c| matches!(c, Candidate::Cast { .. }));
    while decision(&view).kind != Kind::Priority
        || decision(&view).prompt.purpose != Purpose::Priority
    {
        view = answer_with(&mut game, view, |_| true);
    }
    while !view.stack.is_empty() {
        view = answer_with(&mut game, view, |c| matches!(c, Candidate::Pass));
    }
    let found = offer_of(&view, SPLINTER_TWIN).expect("the shortcut is offered");
    assert_eq!(
        found.outcome,
        ShortcutRun::Times {
            default: 1000,
            max: 1_000_000
        }
    );
    propose(&mut game, &view, found.offer, 4);
    let end = to_human_or(&mut game, view);
    let mites: Vec<_> = (end.objects.iter())
        .filter(|o| o.zone == ZoneName::Battlefield && o.name.as_deref() == Some(PESTERMITE))
        .collect();
    assert_eq!(mites.len(), 5);
    assert_eq!(mites.iter().filter(|o| !o.tapped).count(), 5);
    assert_eq!(mites.iter().filter(|o| !o.summoning_sick).count(), 5);
    assert_eq!(shortcut_entries(&game).len(), 1);
}

/// The human controls Exquisite Blood, Sanguine Bond and Soul Warden, with Memnite in hand,
/// against an opponent at 20 life.
fn blood_and_bond() -> Scenario {
    Scenario::new("Exquisite Blood and Sanguine Bond")
        .at(3, P0, TurnStep::Upkeep)
        .battlefield(P0, &[EXQUISITE_BLOOD, SANGUINE_BOND, SOUL_WARDEN])
        .hand(P0, &[MEMNITE])
        .library(P0, &[ISLAND; 5])
        .library(P1, &[ISLAND; 5])
}

/// Passes the human's priority once and plays on to their next decision.
fn pass_once(game: &mut Game, view: &PlayerView) -> PlayerView {
    let pass = (decision(view).candidates.iter())
        .position(|c| matches!(c.option, Candidate::Pass))
        .expect("the human may pass");
    game.choose(
        game.answer(decision(view).id, CandidateIndex(pass as u16))
            .unwrap(),
    );
    to_human_or(game, view.clone())
}

/// With nothing on the stack, passing only changes the step, so the shortcut is not offered.
/// Once the human gains 1 life, with Sanguine Bond's trigger on the stack, it is offered, wins
/// the game, and a save of the game replays to the same end.
#[test]
fn exquisite_blood_with_sanguine_bond_is_offered_on_a_life_gain_and_wins() {
    let (mut game, view) = recorded(&blood_and_bond());
    assert_eq!(decision(&view).kind, Kind::Priority);
    assert!(view.stack.is_empty());
    assert_eq!(offer_of(&view, EXQUISITE_BLOOD), None);

    // Memnite enters, and Soul Warden's trigger gains the human 1 life, triggering the Bond.
    let cast = (decision(&view).candidates.iter())
        .position(|c| matches!(c.option, Candidate::Cast { .. }))
        .expect("Memnite is castable");
    game.choose(
        game.answer(decision(&view).id, CandidateIndex(cast as u16))
            .unwrap(),
    );
    let mut view = to_human_or(&mut game, view);
    while life(&view, Side::YOU) <= 20 {
        view = pass_once(&mut game, &view);
    }
    assert_eq!(life(&view, Side::YOU), 21);
    assert!(!view.stack.is_empty());
    assert_eq!(
        offer_of(&view, EXQUISITE_BLOOD).map(|o| o.outcome),
        Some(ShortcutRun::Win)
    );

    let offer = offer_of(&view, EXQUISITE_BLOOD).unwrap().offer;
    propose(&mut game, &view, offer, 0);
    let end = to_human_or(&mut game, view);
    let Status::Over {
        outcome: OutcomeView::Win { winner, .. },
    } = end.status
    else {
        panic!("the run ends the game: {:?}", end.status);
    };
    assert_eq!(winner, Side::YOU);
    assert!(life(&end, Side::OPPONENT) <= 0);

    let bytes = game.replay().to_bytes().unwrap();
    let file: ReplayFile =
        vellum_session::migrate::to_current(serde_json::from_slice(&bytes).unwrap(), &CARDS)
            .unwrap();
    let (again, reloaded) =
        Game::replay_exactly_with_shortcuts(&CARDS, &file, SESSION, SHORTCUTS).unwrap();
    assert_eq!(reloaded.status, end.status);
    assert_eq!(reloaded.players, end.players);
    assert_eq!(again.state_hash(), game.state_hash());
}

/// Heliod and a Walking Ballista with `counters` counters, and two Plains for Heliod's
/// ability, at the human's first main phase, against an opponent at 20 life.
fn ballista(counters: u8) -> Scenario {
    let permanents: &'static [Permanent] = Box::leak(Box::new([
        Permanent::new(HELIOD_SUN_CROWNED),
        Permanent::new(WALKING_BALLISTA).counters(CounterKind::PlusOne, counters),
        Permanent::new(PLAINS),
        Permanent::new(PLAINS),
    ]));
    Scenario::new("Heliod and Walking Ballista")
        .at(3, P0, TurnStep::Upkeep)
        .permanents(P0, permanents)
        // A shortcut's pieces must be in a decklist, which the battlefield alone does not put them
        // in.
        .library(
            P0,
            &[HELIOD_SUN_CROWNED, WALKING_BALLISTA, ISLAND, ISLAND, ISLAND],
        )
        .library(P1, &[ISLAND; 5])
}

/// Answers the human's open decision with the first candidate that `wanted` accepts.
fn answer_with(
    game: &mut Game,
    view: PlayerView,
    wanted: impl Fn(&Candidate) -> bool,
) -> PlayerView {
    let d = decision(&view);
    let index = (d.candidates.iter())
        .position(|c| wanted(&c.option))
        .unwrap_or_else(|| panic!("no such candidate among {:?}", d.candidates));
    game.choose(game.answer(d.id, CandidateIndex(index as u16)).unwrap());
    to_human_or(game, view)
}

/// Gives Ballista lifelink by hand with Heliod's `{1}{W}` ability, as a player would: the
/// ability, the target, then passing until it resolves.
fn give_lifelink(game: &mut Game, mut view: PlayerView) -> PlayerView {
    let slot_of = |view: &PlayerView, name: &str| {
        (view.objects.iter())
            .find(|o| o.name.as_deref() == Some(name) && o.zone == ZoneName::Battlefield)
            .map(|o| o.slot)
            .unwrap()
    };
    let heliod = slot_of(&view, HELIOD_SUN_CROWNED);
    let ballista = slot_of(&view, WALKING_BALLISTA);
    view = answer_with(
        game,
        view,
        |c| matches!(c, Candidate::Activate { slot, ability: 2, .. } if *slot == heliod),
    );
    // Anything the activation asks on the way: its target, then its payment.
    while decision(&view).kind != Kind::Priority
        || decision(&view).prompt.purpose != Purpose::Priority
    {
        view = answer_with(game, view, |c| {
            matches!(c, Candidate::Object { slot } if *slot == ballista)
                || !matches!(c, Candidate::Object { .. })
        });
    }
    // Pass until the ability resolves and the human has priority with an empty stack.
    while !view.stack.is_empty() {
        view = answer_with(game, view, |c| matches!(c, Candidate::Pass));
    }
    view
}

/// With lifelink on Ballista, which holds two counters (one counter would die as the cost of
/// the first ping, with nothing left for Heliod's trigger to target), the shortcut is offered and drains the
/// opponent from 20 life, and a save of the game replays the run to the same end.
#[test]
fn heliod_and_ballista_with_lifelink_is_offered_and_wins() {
    let (mut game, view) = recorded_until(&ballista(2), main_priority);
    let view = give_lifelink(&mut game, view);
    let offered = offer_of(&view, WALKING_BALLISTA).map(|o| o.outcome);
    assert_eq!(
        offered,
        Some(ShortcutRun::Win),
        "{:?}",
        decision(&view).shortcuts
    );
    let found = offer_of(&view, WALKING_BALLISTA).unwrap();
    // The "Target" option's first alternative drains the opponent and works. Pinging
    // yourself gains as much life as it loses, so that alternative would not win.
    let alternatives = &found.options[0].alternatives;
    assert_eq!(alternatives[0].label, "Opponent");
    assert!(alternatives[0].works);
    assert_eq!(alternatives[1].label, "Yourself");
    assert!(!alternatives[1].works);
    let offer = found.offer;
    propose(&mut game, &view, offer, 0);
    let end = to_human_or(&mut game, view);
    let Status::Over {
        outcome: OutcomeView::Win { winner, .. },
    } = end.status
    else {
        panic!("the run ends the game: {:?}", end.status);
    };
    assert_eq!(winner, Side::YOU);
    assert!(life(&end, Side::OPPONENT) <= 0);

    let bytes = game.replay().to_bytes().unwrap();
    let file: ReplayFile =
        vellum_session::migrate::to_current(serde_json::from_slice(&bytes).unwrap(), &CARDS)
            .unwrap();
    let (again, reloaded) =
        Game::replay_exactly_with_shortcuts(&CARDS, &file, SESSION, SHORTCUTS).unwrap();
    assert_eq!(reloaded.status, end.status);
    assert_eq!(again.state_hash(), game.state_hash());
}

/// Before Ballista has lifelink the pings gain no life, so the trial run does not win and
/// nothing is offered.
#[test]
fn heliod_and_ballista_without_lifelink_is_not_offered() {
    let (_, view) = recorded_until(&ballista(2), main_priority);
    assert_eq!(decision(&view).kind, Kind::Priority);
    assert_eq!(offer_of(&view, WALKING_BALLISTA), None);
}

/// The human's priority in their first main phase, with something on the board to use.
fn main_priority(view: &PlayerView) -> bool {
    matches!(view.status, Status::Deciding { .. })
        && decision(view).kind == Kind::Priority
        && (decision(view).candidates.iter())
            .any(|c| matches!(c.option, Candidate::Activate { .. }))
}

#[test]
fn answering_or_taking_back_a_proposal_none_made_is_refused() {
    use std::sync::mpsc::channel;
    use vellum_session::ipc::{CancelProposalRequest, RespondRequest};
    use vellum_session::protocol::ShortcutResponse;
    use vellum_session::{SessionError, Sessions};

    let (sent, views) = channel();
    let sessions =
        Sessions::new(&CARDS, None, move |u| sent.send(u).unwrap()).with_shortcuts(SHORTCUTS);
    let refused = Err(SessionError::NoProposal { proposal: 3 });
    let respond = |response| RespondRequest {
        proposal: 3,
        response,
    };
    // With no game in progress, and then at the human's first decision of one.
    assert_eq!(
        sessions.respond_shortcut(respond(ShortcutResponse::Accept)),
        refused
    );
    sessions
        .start_game(&crate::sessions::start(2, StopsSetting::SMART), None)
        .unwrap();
    crate::sessions::to_decision(&views);
    for response in [ShortcutResponse::Accept, ShortcutResponse::RespondAt(2)] {
        assert_eq!(sessions.respond_shortcut(respond(response)), refused);
    }
    assert_eq!(
        sessions.cancel_proposal(CancelProposalRequest { proposal: 3 }),
        refused
    );
    assert_eq!(
        sessions.respond_shortcut_as(Seat::P1, respond(ShortcutResponse::Accept)),
        Err(SessionError::NotHuman { seat: 1 })
    );
}
