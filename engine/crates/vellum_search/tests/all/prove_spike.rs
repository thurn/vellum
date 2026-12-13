//! Spike: a search that proves a win for one player with the opponent passing, and whether it
//! finds Doomsday piles in the Legacy Doomsday deck. Not a test of shipped behavior: each test
//! is `#[ignore]` and prints what the prover found and what it cost.
//!
//! The prover plays the real engine on copies of the game. Its own player's decisions branch;
//! every other player's decision is answered with a pass (or the first candidate). It never
//! reads a card its player does not know: a line on which an unknown card leaves its player's
//! library for a hand, the stack or the battlefield is cut off there, unproven.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::time::Instant;

use vellum_card_names::decks::LEGACY_DOOMSDAY;
use vellum_cards::CARDS;
use vellum_cards::names::*;
use vellum_engine::chance::Chance;
use vellum_engine::profile::Limits;
use vellum_engine::{
    Choice, Decision, GameTable, Layout, Opt, Outcome, Profile, Replay, Scratch,
    Seat, SlotId, State, Step, TurnStep, Zone, apply, next,
};
use vellum_engine::card::{Purpose, Types};
use vellum_engine::{DecisionKind,
};
use vellum_scenario::{P0, P1, Scenario};

/// What one proof attempt found.
#[derive(Debug, Default)]
pub struct Proof {
    pub line: Option<Vec<String>>,
    pub nodes: u64,
    pub leaks: u64,
    pub out_of_budget: bool,
}

pub struct Prover<'t, L: Layout> {
    t: &'t GameTable,
    me: Seat,
    /// The last turn the line may reach.
    last_turn: u16,
    budget: u64,
    nodes: u64,
    leaks: u64,
    /// States already shown not to win with at least this much depth left.
    failed: HashMap<u64, u32>,
    x: Scratch<L>,
    /// Decisions searched, by kind, purpose and candidate count.
    pub shapes: HashMap<String, u64>,
}

enum Search {
    Won(Vec<Choice>),
    No,
    Budget,
}


impl<'t, L: Layout> Prover<'t, L> {
    pub fn new(t: &'t GameTable, me: Seat, turns: u16, s: &State<L>, budget: u64) -> Self {
        let mut x = Scratch::new();
        x.events.set_chance(Some(Chance::default()));
        Self {
            t,
            me,
            last_turn: s.turn().number() + turns,
            budget,
            nodes: 0,
            leaks: 0,
            failed: HashMap::new(),
            x,
            shapes: HashMap::new(),
        }
    }

    /// Iterative deepening on the number of the prover's own decisions.
    pub fn prove(&mut self, s: &State<L>, d: &Decision<L>, max_depth: u32) -> Proof {
        let mut s = s.clone();
        s.set_profile(Profile {
            limits: Limits::PLAYER,
            ..Profile::SMART
        });
        let mut proof = Proof::default();
        for (free, depth) in (0..=5).flat_map(|free| (1..=max_depth).map(move |depth| (free, depth))) {
            self.failed.clear();
            match self.search(&s, d, depth, &Ctx { picks: Vec::new(), free }) {
                Search::Won(mut line) => {
                    line.reverse();
                    proof.line = Some(self.describe(&s, d, &line));
                    break;
                }
                Search::Budget => {
                    proof.out_of_budget = true;
                    break;
                }
                Search::No => {}
            }
        }
        proof.nodes = self.nodes;
        proof.leaks = self.leaks;
        proof
    }

    fn search(&mut self, s: &State<L>, d: &Decision<L>, depth: u32, ctx: &Ctx<L>) -> Search {
        if depth == 0 {
            return Search::No;
        }
        *self
            .shapes
            .entry(format!("{:?}/{:?}/{} T{} {:?}", d.kind, d.prompt.purpose, d.len(), s.turn().number(), s.turn().step()))
            .or_default() += 1;
        let mut h = DefaultHasher::new();
        s.hash(&mut h);
        ctx.picks.hash(&mut h);
        let key = h.finish();
        if self.failed.get(&key).is_some_and(|&had| had >= depth) {
            return Search::No;
        }
        let (choices, picking) = self.allowed(s, d, ctx);
        for c in choices {
            self.nodes += 1;
            if self.nodes > self.budget {
                return Search::Budget;
            }
            let mut child_ctx = Ctx { picks: Vec::new(), free: ctx.free };
            if picking {
                child_ctx.picks = ctx.picks.clone();
                if let Some(slot) = d.candidates.object(c)
                    && d.prompt.purpose == Purpose::Search
                {
                    child_ctx.picks.push(slot);
                }
            }
            let mut child = s.clone();
            match self.advance(&mut child, c) {
                Leaf::Won => return Search::Won(vec![c]),
                Leaf::Dead => {}
                Leaf::Decide(next) => match self.search(&child, &next, depth - 1, &child_ctx) {
                    Search::Won(mut line) => {
                        line.push(c);
                        return Search::Won(line);
                    }
                    Search::Budget => return Search::Budget,
                    Search::No => {}
                },
            }
        }
        self.failed.insert(key, depth);
        Search::No
    }

    /// The choices worth trying at `d`, and whether the decision is part of choosing cards
    /// for the top of a library.
    ///
    /// Cards chosen to go on top of a library in any order are committed top first: the first
    /// `ctx.free` picks are the top of the library in the order picked, and later picks take
    /// the first candidate, filler that a line within the horizon does not reach. The order
    /// prompt that follows is answered in the order picked.
    ///
    /// A pass from the first main phase with an empty stack and no creature to attack with
    /// leads to the second main phase with nothing changed, so it is not tried.
    fn allowed(&self, s: &State<L>, d: &Decision<L>, ctx: &Ctx<L>) -> (Vec<Choice>, bool) {
        let all = (0..d.len()).map(|i| Choice::Index(i as u16));
        if d.kind == DecisionKind::ChooseObject && d.prompt.purpose == Purpose::Search {
            if ctx.picks.len() < ctx.free {
                return (all.collect(), true);
            }
            return (vec![Choice::Index(0)], true);
        }
        if d.kind == DecisionKind::ChooseObject
            && !ctx.picks.is_empty()
            && all.clone().all(|c| d.candidates.object(c).is_some_and(|o| ctx.picks.contains(&o)))
        {
            let first = all
                .min_by_key(|&c| {
                    let o = d.candidates.object(c).unwrap();
                    ctx.picks.iter().position(|&p| p == o)
                })
                .unwrap();
            return (vec![first], true);
        }
        if d.kind == DecisionKind::Priority
            && s.turn().step() == TurnStep::PrecombatMain
            && s.stack().is_empty()
            && !L::Slot::all().any(|slot| {
                s.object(slot).zone() == Zone::Battlefield
                    && s.controller(slot) == self.me
                    && s.derived(slot).types.contains(Types::CREATURE)
            })
        {
            return (
                all.filter(|&c| d.candidates.option(c) != Some(Opt::Pass)).collect(),
                false,
            );
        }
        (all.collect(), false)
    }

    /// Applies `c` and plays on to the prover's next real decision, answering everyone
    /// else's.
    fn advance(&mut self, s: &mut State<L>, c: Choice) -> Leaf<L> {
        let mut c = c;
        loop {
            let unknown = self.unknown_library(s);
            apply(s, self.t, &mut self.x, &mut Replay, c);
            let step = next(s, self.t, &mut self.x, &mut Replay);
            self.x.events.drain_tagged().for_each(drop);
            if self.leaked(s, &unknown) {
                self.leaks += 1;
                return Leaf::Dead;
            }
            match step {
                Step::Over(Outcome::Win(w)) if w == self.me => return Leaf::Won,
                Step::Over(_) => return Leaf::Dead,
                Step::Decide(d) => {
                    if s.turn().number() > self.last_turn {
                        return Leaf::Dead;
                    }
                    if d.decider == self.me && d.len() > 1 {
                        return Leaf::Decide(d);
                    }
                    c = if d.decider == self.me {
                        Choice::Index(0)
                    } else {
                        passive(&d)
                    };
                }
            }
        }
    }

    fn unknown_library(&self, s: &State<L>) -> Vec<L::Slot> {
        L::Slot::all()
            .filter(|&slot| {
                s.object(slot).zone() == Zone::Library
                    && s.object(slot).owner() == Some(self.me)
                    && !s.knows(self.me, slot)
            })
            .collect()
    }

    /// Whether the transition taught the prover's player the identity of some of the
    /// library cards it did not know, but not all of them. Seeing the whole library, as a
    /// search does, reveals only what the decklist already says; seeing part of it reveals
    /// its order, which the prover must not use.
    fn leaked(&self, s: &State<L>, unknown: &[L::Slot]) -> bool {
        let learned = unknown.iter().filter(|&&slot| s.knows(self.me, slot)).count();
        learned > 0 && learned < unknown.len()
    }

    fn describe(&mut self, s: &State<L>, d: &Decision<L>, line: &[Choice]) -> Vec<String> {
        let mut s = s.clone();
        let mut d = d.clone();
        let mut out = Vec::new();
        for &c in line {
            out.push(format!(
                "T{} {:?} {:?}: {}",
                s.turn().number(),
                s.turn().step(),
                d.kind,
                name(self.t, &s, &d, c)
            ));
            let before = self.leaks;
            let r = self.advance(&mut s, c);
            let hand: Vec<_> = L::Slot::all()
                .filter(|&o| s.object(o).zone() == Zone::Hand && s.object(o).owner() == Some(self.me))
                .map(|o| format!("{}{}", s.definition(o).name(self.t), if s.knows(self.me, o) { "" } else { "?" }))
                .collect();
            out.push(format!("      hand {hand:?} leak {}", self.leaks - before));

            match r {
                Leaf::Decide(next) => d = next,
                Leaf::Won => out.push("wins".into()),
                Leaf::Dead => out.push("dead?".into()),
            }
        }
        out
    }
}

/// What a line has committed so far to the cards it is putting on top of a library.
struct Ctx<L: Layout> {
    picks: Vec<L::Slot>,
    free: usize,
}

enum Leaf<L: Layout> {
    Won,
    Dead,
    Decide(Decision<L>),
}

/// An opponent's answer: pass, decline, or finish; else the first candidate.
fn passive<L: Layout>(d: &Decision<L>) -> Choice {
    (0..d.len())
        .map(|i| Choice::Index(i as u16))
        .find(|&c| {
            matches!(
                d.candidates.option(c),
                Some(Opt::Pass | Opt::No | Opt::Done | Opt::Keep)
            )
        })
        .unwrap_or(Choice::Index(0))
}

fn name<L: Layout>(t: &GameTable, s: &State<L>, d: &Decision<L>, c: Choice) -> String {

    let card = |slot: L::Slot| s.definition(slot).name(t).to_string();
    if let Some(slot) = d.candidates.object(c) {
        return card(slot);
    }
    match d.candidates.option(c) {
        Some(Opt::Cast { slot, .. }) => format!("cast {}", card(slot)),
        Some(Opt::PlayLand(slot)) => format!("play {}", card(slot)),
        Some(Opt::Activate { slot, .. }) => format!("activate {}", card(slot)),
        Some(Opt::Mana { slot, color }) => format!("tap {} for {color:?}", card(slot)),
        Some(other) => format!("{other:?}"),
        None => format!("{c:?}"),
    }
}

/// The rest of the Doomsday deck once `out` are taken from it, as a static list.
fn rest_of_deck(out: &[&str]) -> &'static [&'static str] {
    let mut cards: Vec<&'static str> = LEGACY_DOOMSDAY
        .iter()
        .flat_map(|&(n, card)| std::iter::repeat_n(card, usize::from(n)))
        .collect();
    for card in out {
        let i = cards.iter().position(|c| c == card).expect("in the deck");
        cards.remove(i);
    }
    Box::leak(cards.into_boxed_slice())
}

fn attempt(title: &'static str, battlefield: &'static [&'static str], hand: &'static [&'static str], turns: u16, depth: u32, budget: u64) {
    let mut out = battlefield.to_vec();
    out.extend_from_slice(hand);
    let scenario = Scenario::new(title)
        .battlefield(P0, battlefield)
        .hand(P0, hand)
        .library(P0, rest_of_deck(&out))
        .battlefield(P1, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND; 20]);
    let (t, s) = vellum_scenario::position(&CARDS, &scenario).unwrap();
    let mut s = s;
    s.set_profile(Profile {
        limits: Limits::PLAYER,
        ..Profile::SMART
    });
    let mut x = Scratch::new();
    let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
        panic!("over");
    };
    assert_eq!(d.decider, P0);
    let library = |known: bool| {
        L_all(&s, |slot| s.object(slot).zone() == Zone::Library && s.object(slot).owner() == Some(P0) && s.knows(P0, slot) == known)
    };
    println!("{title}: library known {} unknown {}", library(true), library(false));
    let start = Instant::now();
    let mut prover = Prover::new(&t, P0, turns, &s, budget);
    let proof = prover.prove(&s, &d, depth);
    let elapsed = start.elapsed();
    println!(
        "{title}: {} in {elapsed:?}, {} nodes, {} leaks, budget hit {}",
        if proof.line.is_some() { "WIN" } else { "no proof" },
        proof.nodes,
        proof.leaks,
        proof.out_of_budget
    );
    let mut shapes: Vec<_> = prover.shapes.iter().collect();
    shapes.sort_by_key(|(_, n)| std::cmp::Reverse(**n));
    for (shape, n) in shapes.iter().take(25) {
        println!("  {n:>9} {shape}");
    }
    if let Some(line) = proof.line {
        for step in line {
            println!("  {step}");
        }
    }
}

#[test]
#[ignore = "spike"]
fn spike_doomsday_now_win_next_turn() {
    attempt(
        "Ritual into Doomsday with Brainstorm and a land in hand",
        &[UNDERGROUND_SEA, UNDERGROUND_SEA, SWAMP],
        &[DARK_RITUAL, DOOMSDAY, BRAINSTORM, ISLAND],
        2,
        40,
        3_000_000,
    );
}

#[test]
#[ignore = "spike"]
fn spike_known_pile_cracks() {
    attempt(
        "Oracle and cyclers this turn",
        &[UNDERGROUND_SEA, ISLAND, SWAMP, UNDERGROUND_SEA],
        &[DARK_RITUAL, DOOMSDAY, THASSAS_ORACLE, STREET_WRAITH, STREET_WRAITH],
        0,
        40,
        3_000_000,
    );
}

#[allow(non_snake_case)]
fn L_all<L: Layout>(_s: &State<L>, f: impl Fn(L::Slot) -> bool) -> usize {
    L::Slot::all().filter(|&slot| f(slot)).count()
}

/// One game of `decks` from `seed`, seat 0 played by the rollout policy, with the prover
/// first at seat 0's decisions when `prove` is set. Returns the outcome, the turn it ended
/// on, how many decisions the prover answered and the longest time one proof took.
fn spike_game(
    seed: u64,
    decks: [&vellum_engine::Decklist; 2],
    sides: [&vellum_engine::Decklist; 2],
    prove: Option<u64>,
) -> (Outcome, u16, u32, std::time::Duration, std::time::Duration) {
    use vellum_engine::{Format, Large, observe};
    use vellum_search::{Agent, AgentDecision, GreedyAgent};
    let t = GameTable::with_sideboards(Format::CONSTRUCTED, &CARDS, decks, sides).unwrap();
    let mut s = State::<Large>::deal(&t, seed, Profile::SMART).unwrap();
    let mut x = Scratch::new();
    let mut agents = [GreedyAgent::new(&t), GreedyAgent::new(&t)];
    let mut proved = 0;
    let mut plan: Vec<String> = Vec::new();
    let mut longest = std::time::Duration::ZERO;
    let mut total = std::time::Duration::ZERO;
    loop {
        if s.turn().number() > 40 {
            return (Outcome::Draw, s.turn().number(), proved, longest, total);
        }
        match next(&mut s, &t, &mut x, &mut Replay) {
            Step::Over(outcome) => return (outcome, s.turn().number(), proved, longest, total),
            Step::Decide(d) => {
                let mut choice = None;
                if d.decider == P0 && d.len() > 1 && !plan.is_empty() {
                    let want = plan.remove(0);
                    choice = (0..d.len())
                        .map(|i| Choice::Index(i as u16))
                        .find(|&c| name(&t, &s, &d, c) == want);
                    if choice.is_none() {
                        plan.clear();
                    }
                }
                let planning_point = d.decider == P0
                    && d.kind == DecisionKind::Priority
                    && s.turn().active() == P0
                    && s.stack().is_empty()
                    && matches!(s.turn().step(), TurnStep::PrecombatMain | TurnStep::PostcombatMain);
                if choice.is_none()
                    && let Some(budget) = prove
                    && planning_point
                {
                    let start = Instant::now();
                    let mut prover = Prover::new(&t, P0, 2, &s, budget);
                    let found = prover.plan(&s, &d, 40);
                    let took = start.elapsed();
                    longest = longest.max(took);
                    total += took;
                    if let Some(mut found) = found {
                        proved += 1;
                        let first = found.remove(0);
                        choice = (0..d.len())
                            .map(|i| Choice::Index(i as u16))
                            .find(|&c| name(&t, &s, &d, c) == first);
                        plan = found;
                    }
                }
                let c = choice.unwrap_or_else(|| {
                    agents[d.decider.index()].choose(
                        observe(&s, &t, &mut x, d.decider),
                        &d,
                        AgentDecision(0),
                    )
                });
                apply(&mut s, &t, &mut x, &mut Replay, c);
            }
        }
    }
}

impl<L: Layout> Prover<'_, L> {
    /// The names of the prover's own choices along a proven win from `d`, if it finds one.
    pub fn plan(&mut self, s: &State<L>, d: &Decision<L>, max_depth: u32) -> Option<Vec<String>> {
        let mut s = s.clone();
        s.set_profile(Profile {
            limits: Limits::PLAYER,
            ..Profile::SMART
        });
        for (free, depth) in (0..=5).flat_map(|free| (1..=max_depth).map(move |depth| (free, depth))) {
            self.failed.clear();
            match self.search(&s, d, depth, &Ctx { picks: Vec::new(), free }) {
                Search::Won(mut line) => {
                    line.reverse();
                    let mut s = s.clone();
                    let mut d = d.clone();
                    let mut names = Vec::new();
                    for c in line {
                        names.push(name(self.t, &s, &d, c));
                        match self.advance(&mut s, c) {
                            Leaf::Decide(next) => d = next,
                            _ => break,
                        }
                    }
                    return Some(names);
                }
                Search::Budget => return None,
                Search::No => {}
            }
        }
        None
    }
}

fn spike_matches(opponent: &str) {
    use vellum_card_names::decks::named;
    let doomsday = named("legacy-doomsday").unwrap();
    let other = named(opponent).unwrap();
    let games: u64 = std::env::var("SPIKE_GAMES").map_or(20, |n| n.parse().unwrap());
    let budget: u64 = std::env::var("SPIKE_BUDGET").map_or(100_000, |n| n.parse().unwrap());
    for prove in [None, Some(budget)] {
        let (mut wins, mut losses, mut draws, mut proved_games) = (0, 0, 0, 0);
        let mut win_turns = Vec::new();
        let mut longest = std::time::Duration::ZERO;
        let mut total = std::time::Duration::ZERO;
        for seed in 0..games {
            let (outcome, turn, proved, long, tot) =
                spike_game(seed, [doomsday.list, other.list], [doomsday.sideboard, other.sideboard], prove);
            longest = longest.max(long);
            total += tot;
            if proved > 0 {
                proved_games += 1;
            }
            eprintln!("seed {seed} prover {prove:?}: {outcome:?} on turn {turn}, {proved} proofs, prover {tot:?}");
            match outcome {
                Outcome::Win(P0) => {
                    wins += 1;
                    win_turns.push(turn);
                }
                Outcome::Win(_) => losses += 1,
                _ => draws += 1,
            }
        }
        win_turns.sort_unstable();
        println!(
            "{opponent} prover {prove:?}: {wins}-{losses}-{draws} over {games}, games with a proof {proved_games}, win turns {win_turns:?}, prover time {total:?}, longest {longest:?}"
        );
    }
}

#[test]
#[ignore = "spike"]
fn spike_matches_vs_jeskai() {
    spike_matches("legacy-jeskai-control");
}

#[test]
#[ignore = "spike"]
fn spike_matches_vs_eldrazi() {
    spike_matches("legacy-eldrazi-aggro");
}
