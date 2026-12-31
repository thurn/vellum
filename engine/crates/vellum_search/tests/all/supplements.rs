//! The Attraction deck and sticker sheets each seat brings to a batch game when
//! `VELLUM_FUZZ_SUPPLEMENTS=unf` asks for them (see `super::batch`), and games that show seeded
//! players opening, visiting and spending tickets.

use crate::common::widening::{Watch, Widened, compares_layouts, play_large, play_watched};
use crate::common::winding::Winding;
use crate::common::{agents, dealt, greedy_pair, play};
use std::collections::HashMap;
use vellum_card::{AttractionPrint, CounterKind, SheetId, Supplement};
use vellum_cards::{CARDS, names};
use vellum_engine::event::Event;
use vellum_engine::state::StackItem;
use vellum_engine::{Format, GameTable, Large, Outcome, Profile, Scratch, Seat, State};

/// Set to `unf` to have both seats bring the supplements of `data/supplement-manifest.json`.
const SUPPLEMENTS_ENV: &str = "VELLUM_FUZZ_SUPPLEMENTS";

/// The sheets a seat registers: the fewest a constructed player may bring (see CR 123.2a).
const SHEETS: u64 = 10;

/// Whether this run asked for supplements.
pub(crate) fn opted_in() -> bool {
    match std::env::var(SUPPLEMENTS_ENV) {
        Err(std::env::VarError::NotPresent) => false,
        Ok(set) if set == "unf" => true,
        other => panic!("{SUPPLEMENTS_ENV} is unset or unf, not {other:?}"),
    }
}

/// Whether `name` is an Attraction, which goes in no library (see CR 718.2).
pub(crate) fn is_attraction(name: &str) -> bool {
    CARDS.attractions().iter().any(|card| card.name == name)
}

/// The Attraction deck of `seat` in game `seed`: one printing of each Attraction that is
/// implemented. Printings of one name differ in their lights, so successive seeds and the two
/// seats take successive printings.
fn attractions(seed: u64, seat: usize) -> Vec<AttractionPrint> {
    let mut by_name: Vec<(&str, Vec<AttractionPrint>)> = Vec::new();
    for (index, card) in CARDS.attractions().iter().enumerate() {
        if CARDS.get(card.name).is_none() {
            continue;
        }
        let print = AttractionPrint(u16::try_from(index).expect("a printing index"));
        match by_name.iter_mut().find(|(name, _)| *name == card.name) {
            Some((_, prints)) => prints.push(print),
            None => by_name.push((card.name, vec![print])),
        }
    }
    by_name
        .iter()
        .map(|(_, prints)| prints[(seed as usize % prints.len() + seat) % prints.len()])
        .collect()
}

/// The sheets of `seat` in game `seed`: a run of different sheets, whose start moves with the
/// seed and the seat, so that a batch brings all 48.
fn sheets(seed: u64, seat: usize) -> Vec<SheetId> {
    let count = u64::from(SheetId::COUNT);
    let first = ((seed % count) * 2 + seat as u64) * SHEETS;
    (first..first + SHEETS)
        .map(|at| SheetId::new((at % count) as u8 + 1))
        .collect()
}

/// The table of game `seed` between `decks`, with each seat's supplements if `supplied`.
pub(crate) fn table(seed: u64, decks: [&[(u8, &'static str)]; 2], supplied: bool) -> GameTable {
    if !supplied {
        return GameTable::new(Format::CONSTRUCTED, &CARDS, decks).expect("a legal table");
    }
    let prints = [0, 1].map(|seat| attractions(seed, seat));
    let brings = [0, 1].map(|seat| Supplement {
        attractions: &prints[seat],
        sheets: &[],
    });
    let mut t =
        GameTable::with_supplements(Format::CONSTRUCTED, &CARDS, &decks, &[], &[], &[], &brings)
            .expect("a legal table");
    for (seat, player) in [Seat::P0, Seat::P1].into_iter().enumerate() {
        t.register_sheets(player, &sheets(seed, seat));
    }
    t
}

/// The game `seed` deals from `t` in `Large`, under the profile [`dealt`] gives that seed.
fn dealt_large(t: &GameTable, seed: u64) -> State<Large> {
    let profile = if seed.is_multiple_of(2) {
        Profile::EXACT
    } else {
        Profile::SMART
    };
    State::<Large>::deal(t, seed, profile).expect("a game")
}

/// Plays game `seed` of `t` with greedy agents or random ones, with `decisions_per_turn`
/// decisions in each turn. Only `Large` keeps the command zone of an Attraction deck, so such a
/// game is dealt in it and compares no layouts.
pub(crate) fn play_dealt(
    t: GameTable,
    seed: u64,
    greedy: bool,
    decisions_per_turn: u16,
    kinds: &mut HashMap<String, u64>,
    watch: Option<Watch<'_>>,
) -> Widened {
    if t.has_attractions() {
        let mut s = dealt_large(&t, seed);
        let mut profile = s.profile();
        profile.limits.decisions_per_turn = decisions_per_turn;
        s.set_profile(profile);
        return if greedy {
            play_large(&t, s, seed, kinds, &mut greedy_pair(&t), watch)
        } else {
            play_large(&t, s, seed, kinds, &mut Winding::pair(seed), watch)
        };
    }
    let (t, mut s) = dealt(t, seed);
    let mut profile = s.profile();
    profile.limits.decisions_per_turn = decisions_per_turn;
    s.set_profile(profile);
    let compare = compares_layouts(seed);
    if greedy {
        play_watched(&t, s, seed, kinds, compare, &mut greedy_pair(&t), watch)
    } else {
        play_watched(&t, s, seed, kinds, compare, &mut Winding::pair(seed), watch)
    }
}

#[test]
fn seeded_supplements_cycle_and_stay_out_of_libraries() {
    let all: std::collections::BTreeSet<u8> = (0..48)
        .flat_map(|seed| sheets(seed, 0))
        .map(SheetId::number)
        .collect();
    assert_eq!(all.len(), 48, "every sheet is brought by some seed");
    assert_ne!(attractions(0, 0), attractions(1, 0), "the lights cycle");
    assert_eq!(attractions(5, 1), attractions(5, 1));
    let deck: &[(u8, &str)] = &[(40, names::SWAMP)];
    let [plain, supplied] = [false, true].map(|on| table(3, [deck, deck], on));
    for player in [Seat::P0, Seat::P1] {
        assert_eq!(plain.deck_len(player), supplied.deck_len(player));
        assert_eq!(supplied.registered_sheets(player).len(), 10);
        assert!(plain.registered_sheets(player).is_empty());
    }
}

#[test]
fn a_supplied_batch_game_finishes() {
    let deck: &[(u8, &str)] = &[
        (8, names::DEADBEAT_ATTENDANT),
        (10, names::TICKETOMATON),
        (22, names::SWAMP),
    ];
    for (seed, greedy) in [(0, false), (1, true)] {
        let t = table(seed, [deck, deck], true);
        let played = play_dealt(t, seed, greedy, 500, &mut HashMap::new(), None);
        assert!(
            !matches!(played.outcome, Outcome::Stalled(_)),
            "seed {seed}: {:?}",
            played.outcome
        );
    }
}

/// Random players with cards that open Attractions and place stickers finish their games, and
/// between them open an Attraction, visit one and pay tickets for a sticker.
#[test]
fn seeded_games_with_supplements_open_visit_and_spend_tickets() {
    let deck: &[(u8, &str)] = &[
        (8, names::DEADBEAT_ATTENDANT),
        (4, names::STEP_RIGHT_UP),
        (10, names::TICKETOMATON),
        (18, names::SWAMP),
    ];
    let (mut opened, mut visited, mut spent) = (false, false, false);
    for seed in 0..12 {
        let t = table(seed, [deck, deck], true);
        let mut s = dealt_large(&t, seed);
        let start = [Seat::P0, Seat::P1].map(|p| (p, s.attraction_deck(p).len()));
        let mut tickets = [0; 2].map(|_: u8| Default::default());
        // A visit ability can resolve with nobody asked anything, so it is read from the events.
        let mut x = Scratch::recording();
        play(&t, &mut s, &mut x, &mut agents(seed), |s, _| {
            opened |= start.iter().any(|&(p, n)| s.attraction_deck(p).len() < n);
            for (held, player) in tickets.iter_mut().zip([Seat::P0, Seat::P1]) {
                let now = s.player_counters_of(player, CounterKind::Ticket);
                spent |= now < *held;
                *held = now;
            }
        });
        visited |= x.events.events().iter().any(|event| {
            matches!(event, Event::Ability { entry }
                if matches!(entry.item, StackItem::Triggered { of, .. }
                    if of.source.is_some_and(|from| s.is_attraction_card(from.slot))))
        });
    }
    assert!(opened, "no game opened an Attraction");
    assert!(visited, "no game visited one");
    assert!(spent, "no game paid tickets for a sticker");
}
