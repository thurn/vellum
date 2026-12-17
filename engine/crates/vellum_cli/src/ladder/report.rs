//! A match to play and its result, as `match.json` and `docs/ladder.md` keep it.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::sprt::{Bar, Pairs, Sprt, Verdict, elo_of_swept_share, spread};
use crate::match_log::game::GameDecision;
use crate::match_log::stats::End;
use crate::match_log::{GameRecord, Verdict as GameVerdict};
use vellum_search::ProverStats;
use crate::positions::Position;
use crate::tournament::wilson;

/// A match to play.
#[derive(Clone, Debug)]
pub struct Match {
    pub challenger: String,
    pub champion: String,
    /// The `--work` budget the names were resolved at, for the record.
    pub work: u64,
    pub bar: Bar,
    /// The most games played.
    pub cap: u32,
    pub seed: u64,
    pub out: PathBuf,
    /// The start positions, by file name; none to start every pair from the shuffle.
    pub positions: Vec<(String, Position)>,
    /// How the games are played.
    pub runner: Runner,
}

/// How a match plays its games.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Runner {
    /// On threads of the match's own process, as the library's tests play: a game that
    /// crashes the process ends the match.
    Threads,
    /// Each game in a child process of this executable, `vellum_cli ladder-game`
    /// ([`super::game`]), so that a game that crashes is played again or skipped.
    Processes(PathBuf),
}

impl Match {
    /// The position pair `pair` starts from: four pairs in five, cycling through the set so
    /// each is used once before any twice; none for the fifth, or without a set.
    pub fn position(&self, pair: u32) -> Option<&(String, Position)> {
        if self.positions.is_empty() || pair % 5 == 4 {
            return None;
        }
        let k = (pair - pair / 5) as usize;
        self.positions.get(k % self.positions.len())
    }

    /// The decks of pair `pair` when it starts from the shuffle in a match with positions: the
    /// decks of a position of the set, the set cycled through one shuffle pair at a time, so
    /// that a set of one matchup measures only that matchup. None without positions, and for a
    /// pair that starts from a position ([`Match::position`]).
    pub fn shuffle_decks(&self, pair: u32) -> Option<&[String; 2]> {
        if self.positions.is_empty() || pair % 5 != 4 {
            return None;
        }
        let k = (pair / 5) as usize;
        Some(&self.positions[k % self.positions.len()].1.decks)
    }
}

impl Match {
    /// What a match directory's `header.json` keeps of this match.
    pub fn header(&self) -> Header {
        Header {
            challenger: self.challenger.clone(),
            champion: self.champion.clone(),
            work: self.work,
            bar: self.bar.name().to_owned(),
            seed: self.seed,
            positions: self
                .positions
                .iter()
                .map(|(name, _)| name.clone())
                .collect(),
        }
    }
}

/// A match directory's `header.json`, written when the match starts: what a later run with
/// the same `--out` must agree on to continue it. The cap is not here, since it may be
/// raised.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Header {
    pub challenger: String,
    pub champion: String,
    pub work: u64,
    pub bar: String,
    pub seed: u64,
    /// The start positions' file names, in order.
    pub positions: Vec<String>,
}

impl Header {
    /// The first field in which `other` differs from this header, with both values.
    pub fn differs(&self, other: &Header) -> Option<String> {
        let d = |v: &dyn std::fmt::Debug| format!("{v:?}");
        let fields = [
            ("challenger", d(&self.challenger), d(&other.challenger)),
            ("champion", d(&self.champion), d(&other.champion)),
            ("work", d(&self.work), d(&other.work)),
            ("bar", d(&self.bar), d(&other.bar)),
            ("seed", d(&self.seed), d(&other.seed)),
            ("positions", d(&self.positions), d(&other.positions)),
        ];
        fields
            .into_iter()
            .find(|(_, a, b)| a != b)
            .map(|(name, a, b)| format!("{name} is {a}, not {b}"))
    }
}

/// A match's result, as `match.json` keeps it.
#[derive(Clone, Debug, Serialize)]
pub struct Report {
    pub date: String,
    pub challenger: String,
    pub champion: String,
    pub budget: String,
    pub bar: &'static str,
    pub sprt: Option<Sprt>,
    pub seed: u64,
    pub cap: u32,
    pub games: u32,
    pub pairs: Pairs,
    /// The pairs by how they started, and the spread (standard deviation) of their pair
    /// scores, 1 swept, a half split, 0 lost: what the positions buy (§4.1).
    pub from_positions: Pairs,
    pub from_shuffle: Pairs,
    pub spread_positions: f64,
    pub spread_shuffle: f64,
    /// The challenger's games won, lost and drawn (a stall counts as a draw).
    pub wins: u32,
    pub losses: u32,
    pub draws: u32,
    /// The challenger's share of the points, and its Wilson 95% interval.
    pub score: f64,
    pub score_interval: [f64; 2],
    /// The challenger's Elo over the champion from the decided pairs, and its 95% interval.
    pub elo: f64,
    pub elo_interval: [f64; 2],
    pub llr: Option<f64>,
    pub bounds: Option<[f64; 2]>,
    pub verdict: Verdict,
    /// The games whose process died twice at the same decision, by name, with that decision.
    /// Their pairs are not counted.
    pub crashed: BTreeMap<String, GameDecision>,
    /// The challenger's and the champion's counts over the counted games that recorded them:
    /// none from a match played before the ladder kept them.
    pub sides: [SideStats; 2],
    pub out: String,
}

/// One side's counts over the games of a match that recorded them ([`side_stats`]).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SideStats {
    /// The games counted, and the points the side scored in them (a draw is half).
    pub games: u32,
    pub points: f64,
    /// The games the side won, and the games it lost, by how they ended.
    pub won_by: BTreeMap<String, u32>,
    pub lost_by: BTreeMap<String, u32>,
    pub land_turns: u32,
    pub skipped_land_turns: u32,
    /// The games in which the side resolved a spell that empties its library, and how many of
    /// them it won.
    pub pile_games: u32,
    pub pile_games_won: u32,
    /// The prover's counts summed, for a side whose agent has a prover.
    pub prover: Option<ProverStats>,
}

/// The two sides' counts over `records`, the games of a match that are counted.
pub fn side_stats<'a>(records: impl Iterator<Item = &'a GameRecord>) -> [SideStats; 2] {
    let mut sides = [SideStats::default(), SideStats::default()];
    for r in records {
        let Some(stats) = r.stats else { continue };
        for (i, side) in sides.iter_mut().enumerate() {
            let (win, loss) = if i == 0 {
                (GameVerdict::Win, GameVerdict::Loss)
            } else {
                (GameVerdict::Loss, GameVerdict::Win)
            };
            let mine = stats[i];
            side.games += 1;
            side.points += match r.outcome {
                o if o == win => 1.0,
                o if o == loss => 0.0,
                _ => 0.5,
            };
            if let Some(end) = r.end {
                if r.outcome == win {
                    *side.won_by.entry(end.name().to_owned()).or_default() += 1;
                } else if r.outcome == loss {
                    *side.lost_by.entry(end.name().to_owned()).or_default() += 1;
                }
            }
            side.land_turns += mine.land_turns;
            side.skipped_land_turns += mine.skipped_land_turns;
            side.pile_games += u32::from(mine.pile_spells > 0);
            side.pile_games_won += u32::from(mine.pile_spells > 0 && r.outcome == win);
            if let Some(p) = mine.prover {
                side.prover = Some(side.prover.unwrap_or_default().plus(p));
            }
        }
    }
    sides
}

/// `part` of `whole` as a percentage, or `-` of none.
fn share(part: u32, whole: u32) -> String {
    if whole == 0 {
        "-".to_owned()
    } else {
        format!("{:.1}%", 100.0 * f64::from(part) / f64::from(whole))
    }
}

impl SideStats {
    /// The side's lines for [`Report::text`]: its score, its endings, its skipped land turns,
    /// its pile-spell games and its prover's counts.
    fn text(&self, name: &str) -> String {
        let ends = |by: &BTreeMap<String, u32>| {
            End::ALL
                .iter()
                .map(|e| format!("{} {}", e.name(), by.get(e.name()).copied().unwrap_or(0)))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let score = format!("{:.1}%", 100.0 * self.points / f64::from(self.games));
        let mut out = format!(
            "{name} over {} games: score {}; won by {}; lost by {}\n  land turns {}, skipped {} \
             ({}); pile-spell games {}, won {} ({})\n",
            self.games,
            score,
            ends(&self.won_by),
            ends(&self.lost_by),
            self.land_turns,
            self.skipped_land_turns,
            share(self.skipped_land_turns, self.land_turns),
            self.pile_games,
            self.pile_games_won,
            share(self.pile_games_won, self.pile_games),
        );
        if let Some(p) = self.prover {
            let _ = writeln!(
                out,
                "  prover: attempts {}, proofs {}, adopted {}, completed {}, steps {}, check \
                 steps {}, worlds {}",
                p.attempts, p.proofs, p.adopted, p.completed, p.steps, p.check_steps, p.worlds
            );
        }
        out
    }
}

impl Report {
    /// Fills in the statistics from the counts.
    pub(super) fn tally(&mut self) {
        let points = f64::from(self.wins) + 0.5 * f64::from(self.draws);
        self.score = points / f64::from(self.games.max(1));
        self.score_interval = wilson(points, self.games);
        let decided = self.pairs.swept + self.pairs.lost;
        // Half a pair each way keeps the estimate finite on a clean sweep.
        let q = (f64::from(self.pairs.swept) + 0.5) / (f64::from(decided) + 1.0);
        self.elo = elo_of_swept_share(q);
        let [lo, hi] = wilson(f64::from(self.pairs.swept), decided);
        self.elo_interval = [elo_of_swept_share(lo), elo_of_swept_share(hi)];
        self.llr = self.sprt.map(|test| test.llr(self.pairs));
        self.bounds = self.sprt.map(Sprt::bounds);
        self.spread_positions = spread(self.from_positions);
        self.spread_shuffle = spread(self.from_shuffle);
    }

    /// The match as a `docs/ladder.md` row, under [`ROW_HEADER`]. The suite's open and fixed
    /// counts and the human games since the last promotion (§4.3, §5) are left as `?` for the
    /// hand that adds the row.
    pub fn row(&self) -> String {
        format!(
            "| {} | {} | {} | {} | {} | {:.1}% | {} [{}, {}] | {} | ? / ? | ? |",
            self.date,
            self.challenger,
            self.champion,
            self.budget,
            self.games,
            100.0 * self.score,
            signed(self.elo),
            signed(self.elo_interval[0]),
            signed(self.elo_interval[1]),
            match self.verdict {
                Verdict::Pass => "pass",
                Verdict::Fail => "fail",
                Verdict::Undecided => "undecided",
                Verdict::Audit => "audit",
            },
        )
    }

    /// The match as text, ending with its row.
    pub fn text(&self) -> String {
        let mut out = String::new();
        let _ = write!(
            out,
            "{} v {} at {}, bar {}",
            self.challenger, self.champion, self.budget, self.bar
        );
        if let Some(test) = self.sprt {
            let _ = write!(
                out,
                " (elo {} v {}, alpha {}, beta {})",
                test.elo0, test.elo1, test.alpha, test.beta
            );
        }
        let _ = writeln!(out, ", seed {}", self.seed);
        let _ = writeln!(
            out,
            "games {} (cap {}): {} won, {} lost, {} drawn",
            self.games, self.cap, self.wins, self.losses, self.draws
        );
        let _ = writeln!(
            out,
            "pairs {}: {} swept, {} split, {} lost",
            self.pairs.total(),
            self.pairs.swept,
            self.pairs.split,
            self.pairs.lost
        );
        if self.from_positions.total() > 0 {
            let _ = writeln!(
                out,
                "from positions {}: {} swept, {} split, {} lost, spread {:.3}; from the shuffle \
                 {}: {} swept, {} split, {} lost, spread {:.3}",
                self.from_positions.total(),
                self.from_positions.swept,
                self.from_positions.split,
                self.from_positions.lost,
                self.spread_positions,
                self.from_shuffle.total(),
                self.from_shuffle.swept,
                self.from_shuffle.split,
                self.from_shuffle.lost,
                self.spread_shuffle
            );
        }
        let _ = writeln!(
            out,
            "score {:.1}% [{:.1}, {:.1}]; Elo {} [{}, {}]",
            100.0 * self.score,
            100.0 * self.score_interval[0],
            100.0 * self.score_interval[1],
            signed(self.elo),
            signed(self.elo_interval[0]),
            signed(self.elo_interval[1])
        );
        if self.verdict == Verdict::Audit {
            let result = if self.score_interval[1] >= 0.5 {
                "passed"
            } else {
                "failed"
            };
            let _ = writeln!(out, "audit: {result}");
        } else if let (Some(llr), Some([lo, hi])) = (self.llr, self.bounds) {
            let _ = writeln!(
                out,
                "LLR {llr:.2} in [{lo:.2}, {hi:.2}]: {:?}",
                self.verdict
            );
        }
        for (side, name) in self.sides.iter().zip([&self.challenger, &self.champion]) {
            if side.games > 0 {
                out.push_str(&side.text(name));
            }
        }
        if !self.crashed.is_empty() {
            let games: Vec<String> = self
                .crashed
                .iter()
                .map(|(game, at)| format!("{game} at decision {at}"))
                .collect();
            let _ = writeln!(
                out,
                "crashed {}, their pairs not counted: {}",
                games.len(),
                games.join(", ")
            );
        }
        let _ = writeln!(out, "games in {}\n\n{ROW_HEADER}\n{}", self.out, self.row());
        out
    }
}

/// The header of `docs/ladder.md`'s table.
pub const ROW_HEADER: &str = "| Date | Challenger | Champion | Budget | Games | Score | Elo (95%) \
                              | Verdict | Suite open / fixed | Human games |\n\
                              | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |";

/// The row for a rung dropped before a match, with suite totals in champion-to-challenger order.
pub fn dropped_row(date: &str, challenger: &str, champion: &str, suite: &str) -> String {
    format!("| {date} | {challenger} | {champion} | - | - | - | - | dropped | {suite} | ? |")
}

/// An Elo figure with its sign, whole.
fn signed(elo: f64) -> String {
    if elo.is_finite() {
        format!("{elo:+.0}")
    } else if elo > 0.0 {
        "+inf".to_owned()
    } else {
        "-inf".to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(swept: u32, split: u32, lost: u32) -> Pairs {
        Pairs { swept, split, lost }
    }

    #[test]
    fn the_row_renders() {
        let mut r = Report {
            date: "2026-11-08".to_owned(),
            challenger: "pimc72/hidden/rollout/tuned/anchor+mid@3M".to_owned(),
            champion: "pimc72/hidden/rollout/tuned/anchor@3M".to_owned(),
            budget: "3M".to_owned(),
            bar: "stronger",
            sprt: Bar::Stronger.sprt(),
            seed: 1,
            cap: 2_000,
            games: 700,
            pairs: pairs(120, 162, 68),
            from_positions: Pairs::default(),
            from_shuffle: pairs(120, 162, 68),
            spread_positions: 0.0,
            spread_shuffle: 0.0,
            wins: 400,
            losses: 290,
            draws: 10,
            score: 0.0,
            score_interval: [0.0, 1.0],
            elo: 0.0,
            elo_interval: [0.0, 0.0],
            llr: None,
            bounds: None,
            verdict: Verdict::Pass,
            crashed: BTreeMap::new(),
            sides: Default::default(),
            out: "/tmp/x".to_owned(),
        };
        r.tally();
        assert_eq!(
            r.row(),
            "| 2026-11-08 | pimc72/hidden/rollout/tuned/anchor+mid@3M | \
             pimc72/hidden/rollout/tuned/anchor@3M | 3M | 700 | 57.9% | +49 [+24, +75] | pass | \
             ? / ? | ? |"
        );
        let columns = |s: &str| s.matches('|').count();
        assert_eq!(
            columns(&r.row()),
            columns(ROW_HEADER.lines().next().unwrap())
        );
        assert!(r.text().ends_with(&format!("{}\n", r.row())));
    }
}
