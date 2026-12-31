//! Random games over a named batch of cards, for `just card ingest`'s `fuzz` step: the bar for a
//! supported card includes "fuzz play including the card raises no invariant"
//! (`docs/engine-architecture.md`). A generated scenario plays one card on a small board; only
//! random games show what happens when a batch's cards share a game.
//!
//! `VELLUM_FUZZ_CARDS` names a file of card names, one per line, and `VELLUM_FUZZ_REPORT` the
//! file the test writes, one JSON line per game:
//! `{"pass", "game", "seed", "decks": [[names], [names]], "ok", "failure", "widened", "decisions"}`.
//! A singles game adds `"card"`, the card it plays.
//!
//! - **Pools** (the default). For each pass 0, 1 and 2, the names are ordered by the hash rank
//!   fuzz decks use ([`rank`]), seeded with the pass, and cut into groups of
//!   [`FUZZ_NONBASICS`]. Each group is one deck ([`fuzz_deck_from`]), and deck `2g` plays deck
//!   `2g + 1` with game seed `pass << 32 | g`. A last deck with no partner plays its pass's
//!   deck 0, so every card is in three games. Passes 0 and 1 play both seats with
//!   random agents; pass 2 plays both with `GreedyAgent`, the policy rollouts use, which
//!   answers "yes" and takes the first option, and so finds loops uniform play does not.
//! - **Singles** (when `VELLUM_FUZZ_SINGLES` is set, as pass 3). Each card plays 20 games
//!   between two decks of it and basic lands: 10 with random agents and 10 with `GreedyAgent`.
//!
//! `VELLUM_FUZZ_SUPPLEMENTS=unf` has both seats bring an Attraction deck and sticker sheets
//! ([`crate::supplements`]), and leaves the Attractions out of their libraries.
//!
//! `VELLUM_FUZZ_ROUND=<n>` plays round `n` (0 if unset): the same passes with other decks and
//! other seeds, so a long run plays new games by counting rounds up.
//!
//! A game fails as one of `games::random_games_keep_the_invariants` does: a panic (a debug
//! assertion of an invariant among them), a reference naming no object, a decision with no
//! candidate, a repeated state, or a stall for any reason but the turn limit. A game that spends
//! its decisions for a turn is played again with a player game's budget, since a large board can
//! need more than a rollout's in one turn: only one that spends that too fails. A random player
//! passes whenever it can late in such a turn ([`Winding`]), so an ability that costs {0} does
//! not spend that budget by itself. A game that has
//! more than [`GAME_DECISIONS`] decisions in all fails as "too many decisions", so that no game
//! holds up the run. The limit counts decisions and not seconds, so a game ends the same way on
//! every machine. The test prints a line as each game starts and ends ([`Progress`]) and at every
//! [`STILL_RUNNING`] decisions of one game. Each game runs
//! under `catch_unwind`, so one failure does not end the run, and the test itself passes: the
//! report is what the ingest step reads.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;
use std::time::Instant;

use crate::supplements;
use crate::common::dealt;
use crate::common::greedy_pair;
use crate::common::widening::{Watch, Widened, compares_layouts, play_watched};
use crate::common::winding::Winding;
use vellum_cards::CARDS;
use vellum_cards::decks::{FUZZ_NONBASICS, fuzz_deck_from, rank};
use vellum_engine::card::{CardDef, Supertypes};
use vellum_engine::{Format, GameTable, Limits, Outcome, StallReason};

/// The pool passes: two with random agents, then one with greedy ones.
const PASSES: u64 = 3;

/// The pass number a singles game reports.
const SINGLES_PASS: u64 = PASSES;

/// Games each card plays in singles, half with each agent.
const SINGLES_GAMES: u64 = 20;

/// Env var naming the round: see the module comment.
const ROUND_ENV: &str = "VELLUM_FUZZ_ROUND";

/// Env var carrying the explicit worker grant from `card ingest`'s fuzz step.
const WORKERS_ENV: &str = "VELLUM_FUZZ_JOBS";

/// Plays the batch `VELLUM_FUZZ_CARDS` names and writes a line per game to `VELLUM_FUZZ_REPORT`.
#[test]
#[ignore = "plays the batch a file names: `just card ingest`'s fuzz step runs it"]
fn named_cards_keep_the_invariants() {
    let names = std::env::var("VELLUM_FUZZ_CARDS").expect("VELLUM_FUZZ_CARDS names a file");
    let report = std::env::var("VELLUM_FUZZ_REPORT").expect("VELLUM_FUZZ_REPORT names a file");
    let text = std::fs::read_to_string(&names).expect("the card list");
    let mut cards: Vec<&'static CardDef> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|name| {
            CARDS
                .get(name)
                .unwrap_or_else(|| panic!("{name}: no card file of that name is built"))
        })
        .collect();
    if supplements::opted_in() {
        cards.retain(|card| !supplements::is_attraction(card.name));
    }
    let round = std::env::var(ROUND_ENV).map_or(0, |n| n.parse().expect("a round"));
    let mut jobs = Vec::new();
    for pass in 0..PASSES {
        jobs.extend(pool_pass_jobs(round, pass, &cards));
    }
    if std::env::var_os("VELLUM_FUZZ_SINGLES").is_some() {
        jobs.extend(singles_jobs(round, &cards));
    }
    let workers = worker_limit();
    let mut out = std::io::BufWriter::new(std::fs::File::create(&report).expect("the report"));
    let mut failures = 0;
    let mut games = 0;
    let write = |line: Line| {
        games += 1;
        failures += usize::from(line.failure.is_some());
        writeln!(out, "{}", line.json()).expect("a report line");
        out.flush().expect("the report");
    };
    let started = Instant::now();
    run_jobs(
        &jobs,
        workers,
        |job| job.seed,
        play_job,
        |line| println!("{line}"),
        write,
    );
    let elapsed = started.elapsed().as_secs_f64();
    println!(
        "{failures} of {games} games failed in {elapsed:.2}s ({workers} worker(s)); report in {report}"
    );
}

/// One scheduled game in a batch fuzz run.
struct Job {
    pass: u64,
    game: u64,
    seed: u64,
    decks: [Vec<(u8, &'static str)>; 2],
    names: [Vec<&'static str>; 2],
    card: Option<&'static str>,
    greedy: bool,
}

/// Which games have ended and which are being played, and where the lines that say so go. Each
/// line names every game still being played, so the last line of a run that stopped moving names
/// the game it is stuck in. The lines start with the words by which `card ingest`'s fuzz step
/// finds them and passes them on as progress (`GAME_LINE` in
/// `tools/src/vellum_tools/card_ingest/steps/fuzz.py`).
struct Progress<S> {
    games: usize,
    started: usize,
    ended: usize,
    playing: Vec<u64>,
    say: S,
}

impl<S: FnMut(String)> Progress<S> {
    /// Starts the next game of `jobs`, or answers `None` when all have started.
    fn start<'a, T>(&mut self, jobs: &'a [T], seed: impl Fn(&T) -> u64) -> Option<(usize, &'a T)> {
        let index = self.started;
        let job = jobs.get(index)?;
        self.started += 1;
        self.playing.push(seed(job));
        let line = format!("fuzz game started: seed {}", seed(job));
        self.say(line);
        Some((index, job))
    }

    fn end(&mut self, seed: u64, seconds: f64) {
        self.ended += 1;
        self.playing.retain(|&playing| playing != seed);
        let line = format!(
            "fuzz game ended: {} of {}, {seconds:.1} s, seed {seed}",
            self.ended, self.games
        );
        self.say(line);
    }

    fn say(&mut self, line: String) {
        let seeds: Vec<String> = self.playing.iter().map(u64::to_string).collect();
        (self.say)(if seeds.is_empty() {
            line
        } else {
            format!("{line}; playing {}", seeds.join(", "))
        });
    }
}

/// The worker count from `raw`, falling back to `1` when absent or invalid, and clamped to
/// `available`.
fn parse_worker_limit(raw: Option<&str>, available: usize) -> usize {
    let available = available.max(1);
    raw.and_then(|text| text.trim().parse::<usize>().ok())
        .filter(|&n| n >= 1)
        .map_or(1, |n| n.min(available))
}

fn worker_limit() -> usize {
    let available = std::thread::available_parallelism().map_or(1, usize::from);
    parse_worker_limit(std::env::var(WORKERS_ENV).ok().as_deref(), available)
}

/// Runs `jobs` across at most `workers` scoped threads. Calls `say` with a line as each game
/// starts and ends ([`Progress`]), in whatever order that is, and commits each [`Line`] in `jobs`
/// order, so a slow game holds back the report of the games after it but not the word that they
/// ended. `seed` is the seed of a job's game.
fn run_jobs<T: Sync>(
    jobs: &[T],
    workers: usize,
    seed: impl Fn(&T) -> u64 + Sync,
    run: impl Fn(&T) -> Line + Sync,
    say: impl FnMut(String) + Send,
    mut commit: impl FnMut(Line),
) {
    let progress = Mutex::new(Progress {
        games: jobs.len(),
        started: 0,
        ended: 0,
        playing: Vec::new(),
        say,
    });
    let (tx, rx) = std::sync::mpsc::channel::<(usize, Line)>();
    std::thread::scope(|scope| {
        for _ in 0..workers.min(jobs.len()) {
            let tx = tx.clone();
            let (progress, seed, run) = (&progress, &seed, &run);
            scope.spawn(move || {
                loop {
                    let next = progress.lock().unwrap().start(jobs, seed);
                    let Some((index, job)) = next else {
                        break;
                    };
                    let started = Instant::now();
                    let line = run(job);
                    let seconds = started.elapsed().as_secs_f64();
                    progress.lock().unwrap().end(seed(job), seconds);
                    if tx.send((index, line)).is_err() {
                        break;
                    }
                }
            });
        }
        drop(tx);
        let mut pending: Vec<Option<Line>> = (0..jobs.len()).map(|_| None).collect();
        let mut next_commit = 0;
        for (index, line) in rx {
            pending[index] = Some(line);
            while let Some(ready) = pending.get_mut(next_commit).and_then(Option::take) {
                commit(ready);
                next_commit += 1;
            }
        }
    });
}

/// Plays one scheduled batch game and fills in its report metadata.
fn play_job(job: &Job) -> Line {
    let mut line = play(
        job.seed,
        [job.decks[0].as_slice(), job.decks[1].as_slice()],
        job.greedy,
    );
    line.pass = job.pass;
    line.game = job.game;
    line.decks.clone_from(&job.names);
    line.card = job.card;
    line
}

/// What orders and seeds the decks of pass `pass` of round `round`: no two passes of any rounds
/// share one, and round 0's is the pass number.
fn salt(round: u64, pass: u64) -> u64 {
    round * (PASSES + 1) + pass
}

/// The games of pool pass `pass` of round `round` over `cards`.
fn pool_pass_jobs(round: u64, pass: u64, cards: &[&'static CardDef]) -> Vec<Job> {
    let salt = salt(round, pass);
    let mut order = cards.to_vec();
    order.sort_unstable_by_key(|c| (rank(salt, c.name), c.name));
    let groups: Vec<&[&'static CardDef]> = order.chunks(FUZZ_NONBASICS).collect();
    let decks: Vec<_> = groups
        .iter()
        .map(|group| fuzz_deck_from(salt, &with_basics(group)))
        .collect();
    let games = decks.len().div_ceil(2);
    (0..games)
        .map(|g| {
            let (a, b) = (
                2 * g,
                if 2 * g + 1 < decks.len() {
                    2 * g + 1
                } else {
                    0
                },
            );
            Job {
                pass,
                game: g as u64,
                seed: salt << 32 | g as u64,
                decks: [decks[a].clone(), decks[b].clone()],
                names: [a, b].map(|d| groups[d].iter().map(|c| c.name).collect()),
                card: None,
                greedy: pass == PASSES - 1,
            }
        })
        .collect()
}

/// Round `round`'s singles games over `cards`, half random and half greedy for each card.
fn singles_jobs(round: u64, cards: &[&'static CardDef]) -> Vec<Job> {
    let mut jobs = Vec::with_capacity(cards.len() * usize::try_from(SINGLES_GAMES).unwrap());
    for (i, &card) in cards.iter().enumerate() {
        for j in 0..SINGLES_GAMES {
            let seed = salt(round, SINGLES_PASS) << 32 | (i as u64 * SINGLES_GAMES + j);
            let deck = fuzz_deck_from(seed, &with_basics(&[card]));
            jobs.push(Job {
                pass: SINGLES_PASS,
                game: j,
                seed,
                decks: [deck.clone(), deck],
                names: [vec![card.name], vec![card.name]],
                card: Some(card.name),
                greedy: j >= SINGLES_GAMES / 2,
            });
        }
    }
    jobs
}

/// `cards` and every basic land, as [`fuzz_deck_from`] takes a pool.
fn with_basics(cards: &[&'static CardDef]) -> Vec<&'static CardDef> {
    CARDS
        .cards()
        .iter()
        .copied()
        .filter(|c| c.front().supertypes.contains(Supertypes::BASIC))
        .chain(cards.iter().copied())
        .collect()
}

/// One game's line of the report.
#[derive(Default)]
struct Line {
    pass: u64,
    game: u64,
    seed: u64,
    decks: [Vec<&'static str>; 2],
    card: Option<&'static str>,
    failure: Option<String>,
    widened: Option<&'static str>,
    decisions: Option<u32>,
}

impl Line {
    fn json(&self) -> String {
        let names = |deck: &[&str]| {
            let quoted: Vec<String> = deck.iter().map(|n| quote(n)).collect();
            format!("[{}]", quoted.join(", "))
        };
        let mut s = format!(
            "{{\"pass\": {}, \"game\": {}, \"seed\": {}, \"decks\": [{}, {}], \"ok\": {}, \
             \"failure\": {}, \"widened\": [{}], \"decisions\": {}",
            self.pass,
            self.game,
            self.seed,
            names(&self.decks[0]),
            names(&self.decks[1]),
            self.failure.is_none(),
            self.failure.as_deref().map_or("null".to_owned(), quote),
            self.widened.map_or(String::new(), quote),
            self.decisions.map_or("null".to_owned(), |n| n.to_string()),
        );
        if let Some(card) = self.card {
            let _ = write!(s, ", \"card\": {}", quote(card));
        }
        s.push('}');
        s
    }
}

/// `text` as a JSON string.
fn quote(text: &str) -> String {
    let mut s = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(s, "\\u{:04x}", u32::from(c));
            }
            c => s.push(c),
        }
    }
    s.push('"');
    s
}

/// Plays game `seed` between `decks`, with greedy agents or random ones, and says how it went.
/// The failure is the first line of what failed it.
fn play(seed: u64, decks: [&[(u8, &'static str)]; 2], greedy: bool) -> Line {
    play_within(seed, decks, greedy, GAME_DECISIONS)
}

/// [`play`] with `game_decisions` decisions in the whole game.
fn play_within(
    seed: u64,
    decks: [&[(u8, &'static str)]; 2],
    greedy: bool,
    game_decisions: u32,
) -> Line {
    let line = play_with_budget(
        seed,
        decks,
        greedy,
        Limits::DEFAULT.decisions_per_turn,
        game_decisions,
    );
    if line
        .failure
        .as_deref()
        .is_some_and(|f| f.contains(OVER_BUDGET))
    {
        return play_with_budget(
            seed,
            decks,
            greedy,
            Limits::PLAYER.decisions_per_turn,
            game_decisions,
        );
    }
    line
}

/// What a failure says of a game that spent its decisions for a turn.
const OVER_BUDGET: &str = "stalled on DecisionsPerTurn";

/// The most decisions one game may have: ten times the 39,445 of the longest game that finished
/// among 2,300 random games of 2,400 cards. A random player in it kept activating an ability
/// that costs {0}, Blessing of Leeches's, which is what makes such a game long.
const GAME_DECISIONS: u32 = 394_450;

/// How many decisions a game has between the lines that say it still runs. No usual game has
/// this many.
const STILL_RUNNING: u32 = 10_000;

/// What a failure says of a game that had more than [`GAME_DECISIONS`].
const TOO_MANY: &str = "too many decisions";

/// [`play`] with `decisions_per_turn` decisions in each turn and `game_decisions` in the game.
fn play_with_budget(
    seed: u64,
    decks: [&[(u8, &'static str)]; 2],
    greedy: bool,
    decisions_per_turn: u16,
    game_decisions: u32,
) -> Line {
    let played = catch_unwind(AssertUnwindSafe(|| -> Widened {
        let t = supplements::table(seed, decks, supplements::opted_in());
        let (t, mut s) = dealt(t, seed);
        let mut profile = s.profile();
        profile.limits.decisions_per_turn = decisions_per_turn;
        s.set_profile(profile);
        let mut kinds = HashMap::new();
        let compare = compares_layouts(seed);
        let mut decisions = 0;
        let mut count = |_: &[&'static str]| {
            decisions += 1;
            assert!(
                decisions <= game_decisions,
                "{TOO_MANY}: more than {game_decisions} in one game"
            );
            if decisions.is_multiple_of(STILL_RUNNING) {
                println!("fuzz game still running: {decisions} decisions, seed {seed}");
            }
        };
        let watch: Option<Watch<'_>> = Some(&mut count);
        if greedy {
            let mut greedy = greedy_pair(&t);
            play_watched(&t, s, seed, &mut kinds, compare, &mut greedy, watch)
        } else {
            play_watched(
                &t,
                s,
                seed,
                &mut kinds,
                compare,
                &mut Winding::pair(seed),
                watch,
            )
        }
    }));
    let mut line = Line {
        seed,
        ..Line::default()
    };
    match played {
        Ok(w) => {
            line.widened = w.filled;
            line.decisions = Some(w.decisions);
            if let Outcome::Stalled(reason) = w.outcome
                && !matches!(reason, StallReason::Turns)
            {
                line.failure = Some(format!("stalled on {reason:?} ({:?})", w.ran_out));
            }
        }
        Err(panic) => {
            let text = panic
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| panic.downcast_ref::<&str>().copied())
                .unwrap_or("a panic with no message");
            line.failure = Some(text.lines().next().unwrap_or_default().to_owned());
        }
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Condvar;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// Greedy players of Sun Warriors end a long game with hundreds of red mana from
    /// firebending and spend it five at a time, which is more decisions than a rollout has in
    /// a turn and no loop.
    #[test]
    fn a_turn_with_more_decisions_than_a_rollout_has_is_no_failure() {
        let seed = 12_884_906_201;
        let card = CARDS.get("Sun Warriors").expect("Sun Warriors");
        let deck = fuzz_deck_from(seed, &with_basics(&[card]));
        let short = play_with_budget(
            seed,
            [&deck, &deck],
            true,
            Limits::DEFAULT.decisions_per_turn,
            GAME_DECISIONS,
        );
        assert!(short.failure.is_some_and(|f| f.contains(OVER_BUDGET)));
        assert_eq!(play(seed, [&deck, &deck], true).failure, None);
    }

    /// Varchild's Crusader has an ability that costs {0}. A random player with one of them
    /// kept activating it until one turn had 65,535 decisions.
    #[test]
    fn a_random_player_with_a_free_ability_ends_the_turn() {
        let seed = 12_884_903_434;
        let card = CARDS
            .get("Varchild's Crusader")
            .expect("Varchild's Crusader");
        let deck = fuzz_deck_from(seed, &with_basics(&[card]));
        assert_eq!(play(seed, [&deck, &deck], false).failure, None);
    }

    /// Malicious Advice taps X target permanents, and Luminous Rebuke, in the same decks, costs
    /// less for some targets. To refuse an X too large to pay for, the game once tried every
    /// order of X targets, and this game never ended.
    #[test]
    fn a_game_with_x_targets_and_a_price_read_from_targets_ends() {
        let cards = ["Malicious Advice", "Luminous Rebuke", "Sun Warriors"]
            .map(|name| CARDS.get(name).expect("a card of the pool"));
        let jobs = pool_pass_jobs(0, 0, &cards);
        assert_eq!(jobs[0].seed, 0);
        assert_eq!(play_job(&jobs[0]).failure, None);
    }

    /// The Masamune gives first strike to a creature while it attacks, so what the layers give
    /// changes as combat ends. In a game whose turns can gain or lose steps, the check of
    /// whether the next step is skipped once read the rules in force before that change was
    /// taken in, and both games stopped with "rules read while dirty".
    #[test]
    fn a_game_whose_layers_change_as_combat_ends_reads_no_stale_rules() {
        // The names of each deck, in the order that deals the game that failed.
        let games = [
            (
                42_949_673_002,
                10,
                [
                    "Kitchen Finks| Smite| Braidwood Cup| Cacophodon| Cryptolith Rite| \
                     Kishla Trawlers| Workshop Warchief| Fire Snake| Charismatic Vanguard| \
                     Rafter Demon| Summit Sentinel| Shield-Wall Sentinel| \
                     Samurai of the Pale Curtain| Oracle of Bones| Locust Miser| \
                     Bringer of the Green Dawn| Stinging Shot| Witherbloom Pledgemage| \
                     Wilderland Scrounger| Painted Bluffs| Ephara's Enlightenment| Wipe Away| \
                     Full Throttle",
                    "Cast Away Doubt| Aluren| Thermal Navigator| Harvesttide Infiltrator| \
                     Rising of the Day| Exiled Boggart| Stonehands| Blight Keeper| \
                     Bogslither's Embrace| Spider-Man 2099| Misdirection| The Masamune| \
                     Chambered Nautilus| Sheoldred's Headcleaver| Rumbling Sentry| \
                     Snowfield Sinkhole| Harmonize| Femeref Enchantress| Feebleness| \
                     Tangletrap| Swords to Plowshares| Marvin, Murderous Mimic| Manic Vandal",
                ],
            ),
            (
                94_489_280_553,
                22,
                [
                    "Fleeting Aven| Sweettooth Witch| Watcher Sliver| The Last Ride| \
                     Lady Octopus, Inspired Inventor| Borrowing the East Wind| Avatar Destiny| \
                     Vitalizing Wind| Lucky Offering| Dread| Essence Drain| Ultima| Vanquish| \
                     The Masamune| Craven Giant| Sephiroth, Planet's Heir| Water Tribe Captain| \
                     Lion Sash| Enduring Tenacity| Hammerfist Giant| Harmonize| \
                     Abyssal Specter| Maelstrom Pulse",
                    "Piggy Bank| Wreckage Wickerfolk| Obsessive Search| Slick Imitator| \
                     Loyal Subordinate| Unyielding Krumar| Keening Apparition| \
                     Downwind Ambusher| Mogis's Favor| Broadside Barrage| The Earth King| \
                     White Mage's Staff| Kytheon's Irregulars| Zahur, Glory's Past| Divination| \
                     Sage's Row Denizen| Fire Nation Engineer| Flowstone Kavu| Gemrazer| \
                     Sythis, Harvest's Hand| Sultai Devotee| Ancient Cornucopia| \
                     Capashen Templar",
                ],
            ),
        ];
        for (seed, salt, decks) in games {
            let [a, b] = decks.map(|names: &str| {
                let cards: Vec<_> = names
                    .split("| ")
                    .map(|name| CARDS.get(name).expect(name))
                    .collect();
                assert_eq!(cards.len(), FUZZ_NONBASICS);
                fuzz_deck_from(salt, &with_basics(&cards))
            });
            assert_eq!(play(seed, [&a, &b], true).failure, None, "seed {seed}");
        }
    }

    /// At seven charge counters, The Seriema has "Other tapped legendary creatures you control
    /// have indestructible", which the layers grant it. When a creature such as Black Widow,
    /// Agile Avenger was then tapped or untapped, the layer results were not marked stale.
    #[test]
    fn a_granted_ability_that_asks_what_is_tapped_keeps_the_layer_results_current() {
        let plays = |seed, salt, decks: [&str; 2]| {
            let [a, b] = decks.map(|names| {
                let card = |name| CARDS.get(name).expect("a card of the pool");
                let cards: Vec<_> = names.split("; ").map(card).collect();
                fuzz_deck_from(salt, &with_basics(&cards))
            });
            assert_eq!(play(seed, [&a, &b], false).failure, None);
        };
        plays(
            21,
            0,
            [
                "Golgari Rotwurm; Enduring Curiosity; Lord of the Unreal; \
                 Desecration Elemental; Marvin, Murderous Mimic; Pretending Poxbearers; \
                 Barbarian Outcast; Cram Session; Secret of Bloodbending; Thoughtleech; \
                 Fear of Abduction; Rust Harvester; Conclave Tribunal; Enduring Scalelord; \
                 Xira Arien; Rydia's Return; Oreskos Sun Guide; Shrapnel Blast; Tiger Claws; \
                 Skywing Aven; Time Stop; Divination; Waterlogged Grove",
                "Swarm of Rats; Eusocial Engineering; Volcanic Geyser; Razorkin Hordecaller; \
                 Requiem Angel; Mox Pearl; Sacellum Archers; Fissure Wizard; \
                 Marching Duodrone; Lashwhip Predator; Black Widow, Agile Avenger; \
                 Plundering Predator; Lyla, Holographic Assistant; Thundering Mightmare; \
                 Bog Gnarr; Spike Colony; Alien Symbiosis; Lightning Wolf; The Seriema; \
                 Maelstrom Pulse; Living Brain, Mechanical Marvel; Maul of the Skyclaves; \
                 Attrition",
            ],
        );
        plays(
            55_834_574_854,
            13,
            [
                "Beloved Chaplain; Guided Strike; Extinguish All Hope; Social Climber; \
                 Dimir Informant; Mischievous Pup; Wear Down; Join the Ranks; Cumber Stone; \
                 Heir of the Wilds; Omen of the Sea; Pyroblast; Ketria Triome; Fleeting Aven; \
                 Lyla, Holographic Assistant; Raksha Golden Cub; Numai Outcast; \
                 Qilin's Blessing; Bot Bashing Time; Eastern Paladin; Wolverine Pack; \
                 Kami of the Palace Fields; Cradle of Safety",
                "Faith Healer; Spirit Bonds; Nimble Innovator; Vibrant Cityscape; \
                 Greenside Watcher; Brazen Upstart; Voltaic Servant; Reckless Reveler; \
                 Corrupt Court Official; Leonin Surveyor; The Seriema; Worthy Knight; \
                 Soldevi Golem; Channeler Initiate; Sinew Sliver; Shadowy Backstreet; \
                 Black Widow, Agile Avenger; Army of Allah; Guttersnipe; Kyren Glider; \
                 Hell Mongrel; Pygmy Troll; Luxurious Libation",
            ],
        );
    }

    /// Agatha's Soul Cauldron lends a creature the exhaust ability of an exiled Stampeding
    /// Scurryfoot, which can be activated only once. Its use names the exiled card's slot, whose
    /// number differs between the layouts.
    #[test]
    fn a_use_of_a_lent_ability_is_remembered_alike_in_both_layouts() {
        let decks = [
            &[
                "Duskfang Mentor",
                "Two-Headed Sliver",
                "Ugin's Labyrinth",
                "Ultros, Obnoxious Octopus",
                "Wrath of God",
                "Hate Weaver",
                "Torbran, Thane of Red Fell",
                "Stealer of Secrets",
                "Scrounging Skyray",
                "Seething Song",
                "Tornado Elemental",
                "Mechan Shieldmate",
                "Rising of the Day",
                "Clash of Titans",
                "Hired Claw",
                "Dawnbringer Charioteers",
                "Battered Golem",
                "Aviation Pioneer",
                "Expanded Anatomy",
                "Sephiroth's Intervention",
                "Vulshok Sorcerer",
                "Ertha Jo, Frontier Mentor",
                "Trigon of Rage",
            ],
            &[
                "False Defeat",
                "Sulfur Elemental",
                "The Legend of Kyoshi",
                "Leech Gauntlet",
                "Birchlore Rangers",
                "Rictus Robber",
                "Shattered Dreams",
                "Desecration Elemental",
                "Frog Butler",
                "Vinelasher Kudzu",
                "Sentinel of the Nameless City",
                "Glorious Decay",
                "Restoration Magic",
                "Abyssal Specter",
                "Stampeding Scurryfoot",
                "Icetill Explorer",
                "Orcish Bloodpainter",
                "Glidedive Duo",
                "Agatha's Soul Cauldron",
                "Battlewand Oak",
                "Hot Dog Cart",
                "Lunar Convocation",
                "Aphetto Grifter",
            ],
        ]
        .map(|names: &[&str; 23]| {
            let cards = names.map(|name| CARDS.get(name).expect("a card of the pool"));
            fuzz_deck_from(24, &with_basics(&cards))
        });
        let line = play(103_079_215_136, [&decks[0], &decks[1]], false);
        assert_eq!(line.failure, None);
    }

    /// The budget of a game counts its decisions, so the same game passes or fails it on every
    /// run, and the failure is what `card ingest`'s fuzz step rejects a card for.
    #[test]
    fn a_game_past_its_decision_budget_fails_the_same_way_each_time() {
        let card = CARDS.get("Grizzly Bears").expect("Grizzly Bears");
        for greedy in [false, true] {
            let seed = 5;
            let deck = fuzz_deck_from(seed, &with_basics(&[card]));
            let whole = play(seed, [&deck, &deck], greedy);
            assert_eq!(whole.failure, None);
            let decisions = whole.decisions.expect("a finished game's decisions");
            let within = |budget| play_within(seed, [&deck, &deck], greedy, budget);
            assert_eq!(within(decisions).json(), whole.json());
            let past = within(decisions - 1);
            assert_eq!(
                past.failure,
                Some(format!(
                    "{TOO_MANY}: more than {} in one game",
                    decisions - 1
                ))
            );
            assert_eq!(within(decisions - 1).json(), past.json());
        }
    }

    /// The first game cannot end until the line for the second is out: were that line held back
    /// for the report's order, this test would hang.
    #[test]
    fn a_game_that_ends_is_reported_while_an_earlier_one_still_runs() {
        let said = Mutex::new(Vec::new());
        let changed = Condvar::new();
        let mut committed = Vec::new();
        run_jobs(
            &[10, 11],
            2,
            |&seed| seed,
            |&seed| {
                if seed == 10 {
                    let lines = said.lock().unwrap();
                    let waiting = |lines: &mut Vec<String>| {
                        !lines.iter().any(|line| line.contains("ended: 1 of 2"))
                    };
                    drop(changed.wait_while(lines, waiting).unwrap());
                }
                Line {
                    seed,
                    ..Line::default()
                }
            },
            |line| {
                said.lock().unwrap().push(line);
                changed.notify_all();
            },
            |line| committed.push(line.seed),
        );
        let said = said.into_inner().unwrap();
        assert_eq!(said[0], "fuzz game started: seed 10; playing 10");
        assert_eq!(said[1], "fuzz game started: seed 11; playing 10, 11");
        assert!(said[2].starts_with("fuzz game ended: 1 of 2, "), "{said:?}");
        assert!(said[2].ends_with(" s, seed 11; playing 10"), "{said:?}");
        assert!(said[3].starts_with("fuzz game ended: 2 of 2, "), "{said:?}");
        assert!(said[3].ends_with(" s, seed 10"), "{said:?}");
        assert_eq!(committed, [10, 11]);
    }

    #[test]
    fn worker_limit_falls_back_to_one_and_clamps_to_available() {
        assert_eq!(parse_worker_limit(None, 8), 1);
        assert_eq!(parse_worker_limit(Some(""), 8), 1);
        assert_eq!(parse_worker_limit(Some("0"), 8), 1);
        assert_eq!(parse_worker_limit(Some("-2"), 8), 1);
        assert_eq!(parse_worker_limit(Some("many"), 8), 1);
        assert_eq!(parse_worker_limit(Some("1"), 8), 1);
        assert_eq!(parse_worker_limit(Some(" 3 "), 8), 3);
        assert_eq!(parse_worker_limit(Some("16"), 4), 4);
        assert_eq!(parse_worker_limit(Some("4"), 0), 1);
    }

    #[test]
    fn parallel_run_commits_byte_identical_report_and_bounds_workers() {
        struct FakeJob {
            pass: u64,
            game: u64,
            seed: u64,
            card: Option<&'static str>,
            failure: Option<&'static str>,
            widened: Option<&'static str>,
        }

        let jobs = [
            FakeJob {
                pass: 0,
                game: 0,
                seed: 10,
                card: None,
                failure: None,
                widened: Some("battlefield"),
            },
            FakeJob {
                pass: 0,
                game: 1,
                seed: 11,
                card: None,
                failure: Some("seed 11: boom"),
                widened: None,
            },
            FakeJob {
                pass: 2,
                game: 0,
                seed: 12,
                card: None,
                failure: None,
                widened: None,
            },
            FakeJob {
                pass: 3,
                game: 0,
                seed: 13,
                card: Some("Ant"),
                failure: Some("stalled on DecisionsPerTurn (None)"),
                widened: Some("stack"),
            },
        ];

        let run_with = |workers: usize, sync_out_of_order: bool| -> (String, usize) {
            let active = AtomicUsize::new(0);
            let peak = AtomicUsize::new(0);
            let gate = Mutex::new(false);
            let ready = Condvar::new();
            let mut out = String::new();
            run_jobs(
                &jobs,
                workers,
                |job| job.seed,
                |job| {
                    let now = active.fetch_add(1, Ordering::SeqCst) + 1;
                    peak.fetch_max(now, Ordering::SeqCst);
                    if sync_out_of_order {
                        if job.seed == 10 {
                            // Hold the first job until a later job has finished so the commit
                            // path must buffer out-of-order completions.
                            let mut released = gate.lock().unwrap();
                            while !*released {
                                released = ready.wait(released).unwrap();
                            }
                        } else {
                            *gate.lock().unwrap() = true;
                            ready.notify_all();
                        }
                    }
                    active.fetch_sub(1, Ordering::SeqCst);
                    Line {
                        pass: job.pass,
                        game: job.game,
                        seed: job.seed,
                        decks: [vec!["Ant"], vec!["Bee"]],
                        card: job.card,
                        failure: job.failure.map(str::to_owned),
                        widened: job.widened,
                        decisions: Some(42),
                    }
                },
                |_| {},
                |line| {
                    out.push_str(&line.json());
                    out.push('\n');
                },
            );
            (out, peak.load(Ordering::SeqCst))
        };

        let (serial, serial_peak) = run_with(1, false);
        let (parallel, parallel_peak) = run_with(2, true);
        assert_eq!(serial_peak, 1);
        assert!(parallel_peak <= 2);
        assert_eq!(parallel, serial);
    }
}
