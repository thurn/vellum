//! The four Commander test-bed decks (`commander-adeline`, `commander-urza`, `commander-reki`
//! and `commander-griselbrand`) dealt together in one four-seat game. The rules library's own
//! multiplayer tests cannot load real cards, so these live beside the card registry: the deal,
//! and seeded random games that check every invariant and reference in a debug build.

use crate::fixtures::formats::COMMANDER_FORMAT;
use std::panic::{AssertUnwindSafe, catch_unwind};

use vellum_card_names::decks::{COMMANDER_DECKS, named};
use vellum_cards::CARDS;
use vellum_engine::ids::LargeCardIx;
use vellum_engine::rng::SplitMix64;
use vellum_engine::{
    Choice, GameTable, Large, Profile, Replay, Scratch, State, Step, Zone, ZoneKey, apply, next,
};

use vellum_kernel::format::DeckRole;

/// Every seat holds its own deck's 99 cards in library and hand, and its commander in the
/// command zone (CR 903.6 and 903.8).
#[test]
fn a_four_seat_game_deals_all_four_decks_with_commanders_in_the_command_zone() {
    let decks: Vec<_> = COMMANDER_DECKS
        .iter()
        .map(|&key| named(key).unwrap())
        .collect();
    let t = commander_table();
    assert_eq!(t.seats(), 4);
    assert_eq!(
        t.format().decks(),
        &[DeckRole::Commander, DeckRole::Library, DeckRole::Companion]
    );
    assert_eq!(t.format().losses().commander_damage, Some(21));
    let s = State::<Large>::deal(&t, 1, Profile::EXACT).unwrap();
    for (seat, deck) in s.seated().in_seat_order().zip(&decks) {
        let commanders: Vec<_> = deck
            .commanders
            .iter()
            .map(|name| t.index_named::<LargeCardIx>(name).unwrap())
            .collect();
        assert_eq!(
            t.commander::<LargeCardIx>(seat).collect::<Vec<_>>(),
            commanders
        );
        assert_eq!(t.deck_len(seat), 99);
        let held = s.zone(ZoneKey::Of(seat, Zone::Hand));
        let hand = s.unstacked(held).count() as usize;
        assert_eq!(s.library(seat).len() + hand, 99);
        let waiting = s.command_zone() & s.commanders_of(seat);
        assert_eq!(s.unstacked(waiting).count(), 1);
        assert_eq!(s.player(seat).life(), 40);
    }
}

/// The four test-bed decks dealt into one four-seat Commander table.
fn commander_table() -> GameTable {
    let decks: Vec<_> = COMMANDER_DECKS
        .iter()
        .map(|&key| named(key).unwrap())
        .collect();
    let lists: Vec<&[(u8, &str)]> = decks.iter().map(|deck| deck.list).collect();
    let leaders: Vec<[(u8, &str); 1]> =
        decks.iter().map(|deck| [(1, deck.commanders[0])]).collect();
    let leader_lists: Vec<&[(u8, &str)]> = leaders.iter().map(<[_; 1]>::as_slice).collect();
    GameTable::with_commanders(COMMANDER_FORMAT, &CARDS, &lists, &leader_lists, &[]).unwrap()
}

/// Plays game `seed` of `t` with seeded random choices to its end or its hundredth turn. In a
/// debug build `next` and `apply` check every invariant and reference at each decision
/// (`assert_sound`), and panic where one fails. `Err` names the seed, the choices and the
/// panic. With `trace`, prints each decision and the battlefield before it, to find the
/// position that failed.
fn play(t: &GameTable, seed: u64, trace: bool) -> Result<(), String> {
    let mut choices: Vec<u16> = Vec::new();
    let played = catch_unwind(AssertUnwindSafe(|| {
        let mut s = State::<Large>::deal(t, seed, Profile::EXACT).unwrap();
        let mut x = Scratch::new();
        let mut rng = SplitMix64::new(seed);
        loop {
            if trace {
                print_board(t, &s);
            }
            let Step::Decide(d) = next(&mut s, t, &mut x, &mut Replay) else {
                return;
            };
            if s.turn().number() > 100 {
                return;
            }
            let c = Choice(u16::try_from(rng.below(d.len() as u64)).unwrap());
            if trace {
                eprintln!("{} -> {}", vellum_scenario::describe(t, &s, &d), c.index());
            }
            choices.push(c.index());
            apply(&mut s, t, &mut x, &mut Replay, c);
        }
    }));
    played.map_err(|panic| {
        let why = (panic.downcast_ref::<String>().cloned())
            .or_else(|| panic.downcast_ref::<&str>().map(|&m| m.to_owned()))
            .unwrap_or_default();
        format!("seed {seed}, choices {choices:?}: {why}")
    })
}

/// The pending step, the delayed triggers and each permanent, for [`play`]'s trace.
fn print_board(t: &GameTable, s: &State<Large>) {
    let turn = s.turn();
    eprintln!(
        "--- turn {} active {} pending {:?}",
        turn.number(),
        turn.active(),
        s.pending()
    );
    for delayed in s.delayed() {
        eprintln!("  delayed {delayed:?} from {}", t.def(delayed.of.card).name);
    }
    for (slot, d) in s.permanents_with_derived() {
        let o = s.object(slot);
        eprintln!(
            "  {slot:?} x{} {} controller {} types {:?} keywords {:?} tapped {} sick {} attacking {:?}",
            s.multiplicity(slot),
            s.name(t, slot),
            d.controller,
            { d.types },
            { d.keywords },
            o.is_tapped(),
            o.is_summoning_sick(),
            o.attack_target()
        );
    }
}

/// Seeds of four-seat games that once failed a check in a debug build: 246 the attack
/// reference, where Propaganda taxed attacks on one opponent only; 31 the stacked-token
/// invariant, where a new stack of tokens took the slot of an exiled token that a delayed
/// return still named.
#[test]
fn commander_games_that_once_failed_a_check_play_through() {
    let t = commander_table();
    for seed in [246, 31] {
        play(&t, seed, false).unwrap();
    }
}

/// Plays seeded four-seat Commander games of the four test-bed decks with random choices,
/// on every core. `VELLUM_COMMANDER_ROLLOUTS=<first seed>+<games>` says which games, and
/// `VELLUM_COMMANDER_TRACE=<seed>` prints that game's decisions and boards.
#[test]
#[ignore = "plays many four-seat games: set VELLUM_COMMANDER_ROLLOUTS"]
fn commander_rollouts_keep_the_references() {
    let spec = std::env::var("VELLUM_COMMANDER_ROLLOUTS").unwrap_or_else(|_| "0+200".to_owned());
    let (first, n) = spec
        .split_once('+')
        .and_then(|(first, n)| Some((first.parse::<u64>().ok()?, n.parse::<u64>().ok()?)))
        .unwrap_or_else(|| panic!("VELLUM_COMMANDER_ROLLOUTS is not <first>+<games>: {spec}"));
    let traced: Option<u64> = std::env::var("VELLUM_COMMANDER_TRACE")
        .ok()
        .and_then(|seed| seed.parse().ok());
    let t = commander_table();
    let seeds: Vec<u64> = (first..first + n).collect();
    let threads = std::thread::available_parallelism().map_or(4, usize::from);
    let failures: Vec<String> = std::thread::scope(|scope| {
        let t = &t;
        let handles: Vec<_> = seeds
            .chunks(seeds.len().div_ceil(threads).max(1))
            .map(|chunk| {
                scope.spawn(move || {
                    (chunk.iter())
                        .filter_map(|&seed| play(t, seed, traced == Some(seed)).err())
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect()
    });
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
