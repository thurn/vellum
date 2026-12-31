//! Random games over the cards implemented so far, shared by the test binaries.

// Each test binary uses its own part of this module.
#![allow(dead_code)]

use std::hash::{DefaultHasher, Hash, Hasher};

use vellum_cards::CARDS;
use vellum_cards::decks::{fuzz_deck, test_pairing};
use vellum_engine::rng::SplitMix64;
use vellum_engine::{
    Decision, Format, GameTable, Layout, Observation, Outcome, Profile, Replay, Scratch, Seat,
    State, Step, apply, next, observe,
};
use vellum_kernel::format::{
    DeckRoles, FormatRules, Mulligan, SeatRange, StartingLife, StartingPlayer, Teams, ZoneRule,
};
use vellum_search::{
    Agent, AgentDecision, Budget, DEEP_SEARCHER, DEEP_SEER_UNANCHORED, GameAgent, GreedyAgent,
    RandomAgent, deep_family,
};
use vellum_test_files::overlong::{Overlong, in_time};

pub mod widening;
pub mod winding;

pub(crate) const SHARED_ZONES_FORMAT: Format = Format::new(FormatRules {
    zones: ZoneRule::SharedLibraryAndGraveyard,
    mulligan: Mulligan::LondonWithFreeRedraw,
    seats: SeatRange { min: 2, max: 2 },
    starting_life: StartingLife::Each(20),
    decks: DeckRoles::SharedLibrary,
    minimum_deck: None,
    maximum_sideboard: 0,
    commander_damage: None,
    poison: 10,
    starts: StartingPlayer::PlayOrDraw,
    teams: Teams::None,
});

pub(crate) const COMMANDER_FORMAT: Format = Format::new(FormatRules {
    zones: ZoneRule::PerPlayer,
    mulligan: Mulligan::London,
    seats: SeatRange { min: 2, max: 6 },
    starting_life: StartingLife::Each(40),
    decks: DeckRoles::CommanderLibraryAndCompanion,
    minimum_deck: None,
    maximum_sideboard: 1,
    commander_damage: Some(21),
    poison: 10,
    starts: StartingPlayer::PlayOrDraw,
    teams: Teams::None,
});

/// A game between two fuzz decks drawn from `seed`, under the exact profile on even seeds and
/// smart stops on odd ones.
pub fn game(seed: u64) -> (GameTable, State) {
    let decks = [fuzz_deck(seed), fuzz_deck(seed.wrapping_add(1 << 32))];
    let t = GameTable::new(
        Format::CONSTRUCTED,
        &CARDS,
        [decks[0].as_slice(), decks[1].as_slice()],
    )
    .unwrap();
    dealt(t, seed)
}

/// A game between the two decks of [`pairing`]`(seed)`, shuffled by `seed`, under the
/// profile [`game`] picks. Assertions about how a game goes (how long it lasts, what it
/// reaches) play these decks, which do not change as cards are written.
pub fn fixed_game(seed: u64) -> (GameTable, State) {
    dealt(pairing(seed), seed)
}

/// The game `seed` deals from `t`, under the exact profile on even seeds and smart stops on
/// odd ones.
pub fn dealt(t: GameTable, seed: u64) -> (GameTable, State) {
    let profile = if seed.is_multiple_of(2) {
        Profile::EXACT
    } else {
        Profile::SMART
    };
    let s = State::new(&t, seed, profile).unwrap();
    (t, s)
}

/// The table of the `seed`th pairing of [`test_pairing`] whose decks both have at most 60
/// cards. The 61-card Lands deck is left out, as it was when [`State`]'s library held 60
/// cards, so the games these tests expect are the ones they were written against.
pub fn pairing(seed: u64) -> GameTable {
    let size = |list: &[(u8, &str)]| list.iter().map(|&(n, _)| usize::from(n)).sum::<usize>();
    let mut left = seed;
    for k in 0.. {
        let [a, b] = test_pairing(k);
        if size(a.list) > 60 || size(b.list) > 60 {
            continue;
        }
        if left == 0 {
            return GameTable::new(Format::CONSTRUCTED, &CARDS, [a.list, b.list]).unwrap();
        }
        left -= 1;
    }
    unreachable!()
}

/// The table of a game between the decks `keys` name ([`vellum_cards::decks::named`]), for a
/// test of what a card does in play that needs one of them.
pub fn table_of(keys: [&str; 2]) -> GameTable {
    let [a, b] = keys.map(|key| vellum_cards::decks::named(key).unwrap());
    GameTable::new(Format::CONSTRUCTED, &CARDS, [a.list, b.list]).unwrap()
}

/// Names the game when the engine panics during it or when it does not end ([`Overlong`]).
pub struct GameSeed {
    seed: u64,
    _overlong: Overlong,
}

impl GameSeed {
    pub fn new(seed: u64) -> GameSeed {
        // The test's name says which search played it.
        let test = std::thread::current().name().unwrap_or("").to_owned();
        GameSeed {
            seed,
            _overlong: Overlong::watch(format!("{test} seed {seed}")),
        }
    }
}

impl Drop for GameSeed {
    fn drop(&mut self) {
        if std::thread::panicking() {
            eprintln!("the panic was in the game with seed {}", self.seed);
        }
    }
}

/// A random agent per seat, seeded from the game's seed.
pub fn agents(seed: u64) -> [RandomAgent; 2] {
    [RandomAgent::new(seed * 2), RandomAgent::new(seed * 2 + 1)]
}

/// A greedy agent for each of two seats. They are boxed because each holds several kilobytes, and
/// a pair of them would take more of the stack than Clippy lets one array.
pub fn greedy_pair(t: &GameTable) -> [Box<GreedyAgent>; 2] {
    [(); 2].map(|()| Box::new(GreedyAgent::new(t)))
}

/// A random agent for each of `seats` seats, seeded from the game's seed.
pub fn agents_for(seed: u64, seats: usize) -> Vec<RandomAgent> {
    assert!(
        seats <= Seat::MAX,
        "at most {} seats, not {seats}",
        Seat::MAX
    );
    (0..seats)
        .map(|i| RandomAgent::new(seed.wrapping_mul(Seat::MAX as u64).wrapping_add(i as u64)))
        .collect()
}

/// Plays a game to the end with `agents`, calling `watch` at every decision before it is
/// answered.
pub fn play<L: Layout>(
    t: &GameTable,
    s: &mut State<L>,
    x: &mut Scratch<L>,
    agents: &mut [impl Agent<L>; 2],
    watch: impl FnMut(&State<L>, &Decision<L>),
) -> Outcome {
    play_seats(t, s, x, agents.as_mut_slice(), watch)
}

/// Plays a game of any seat count (up to [`Seat::MAX`]) to the end with `agents`, calling
/// `watch` at every decision before it is answered.
pub fn play_seats<L: Layout>(
    t: &GameTable,
    s: &mut State<L>,
    x: &mut Scratch<L>,
    agents: &mut [impl Agent<L>],
    mut watch: impl FnMut(&State<L>, &Decision<L>),
) -> Outcome {
    assert!(
        agents.len() <= Seat::MAX && agents.len() == usize::from(t.seats()),
        "expected {} agents, got {}",
        t.seats(),
        agents.len()
    );
    let mut asked = [AgentDecision(0); Seat::MAX];
    loop {
        match next(s, t, x, &mut Replay) {
            Step::Over(outcome) => return outcome,
            Step::Decide(d) => {
                watch(s, &d);
                // A paused resolution is seen where its body stopped (§7.3).
                let i = d.decider.index();
                let c = agents[i].choose(observe(s, t, x, d.decider), &d, asked[i].take());
                apply(s, t, x, &mut Replay, c);
            }
        }
    }
}

pub fn fingerprint(s: &State) -> u64 {
    let mut h = DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

/// How many games to play: `VELLUM_FUZZ_GAMES` when set, for a long run on demand, else
/// `default`.
pub fn games(default: u64) -> u64 {
    std::env::var("VELLUM_FUZZ_GAMES").map_or(default, |n| n.parse().expect("a game count"))
}

/// The first seed of a fuzz run: `VELLUM_FUZZ_FIRST_SEED` when set, else 0. A run of `n` games
/// plays the seeds from it up, so runs started from different seeds play different games.
pub fn first_seed() -> u64 {
    std::env::var("VELLUM_FUZZ_FIRST_SEED").map_or(0, |n| n.parse().expect("a seed"))
}

/// The seeds of a fuzz run of `n` games, from [`first_seed`]. A search that has used its time
/// ends before the `n`th ([`in_time`]).
pub fn seeds(n: u64) -> impl Iterator<Item = u64> {
    let first = first_seed();
    in_time(first..first + n)
}

/// The state redealt from what `viewer` knows of `s` ([`Observation::determinize`]), under the
/// budgets search plays under ([`State::search_limits`]). `next` counts each decision it returns
/// toward the turn's budget, and `s` has counted its open decision already, as has the redealt
/// copy, which carries the same count. Asking the copy with `next` counts that decision a
/// second time, so at the turn's last budgeted decision the copy would stall where `s` offers
/// the decision. Search gives its copies the same room before it asks them anything.
pub fn redeal<L: Layout>(
    s: &State<L>,
    viewer: Seat,
    t: &GameTable,
    rng: &mut SplitMix64,
) -> State<L> {
    let mut det = Observation::new(s, viewer).determinize(t, rng);
    det.set_profile(Profile {
        limits: det.search_limits(),
        ..det.profile()
    });
    det
}

/// The engine steps a long-think agent spends on a decision in the tests, in place of its usual
/// 30M, so that a debug build plays a whole game in seconds.
pub const SMALL_WORK: u64 = 400;

/// The agent `name` with a small budget: the registry's own constructor for the agents that
/// take a budget, and the long-think agents' families at [`SMALL_WORK`], since those ignore
/// the budget they are given.
pub fn cheap(
    t: &GameTable,
    name: &str,
    new: fn(&GameTable, u64, Budget) -> Box<dyn GameAgent + Send>,
    seed: u64,
) -> Box<dyn GameAgent + Send> {
    let family = match name {
        "pimc72-hidden-30m-anchor" => Some(DEEP_SEARCHER),
        "pimc18-omniscient-30m" => Some(DEEP_SEER_UNANCHORED),
        _ => None,
    };
    if name == vellum_search::ADAPTIVE {
        return vellum_search::adaptive(t, seed, SMALL_WORK, 1, None);
    }
    match family {
        Some(family) => deep_family(t, seed, family, SMALL_WORK),
        None => new(
            t,
            seed,
            Budget {
                iterations: 4,
                trees: 1,
                parallel: false,
            },
        ),
    }
}
