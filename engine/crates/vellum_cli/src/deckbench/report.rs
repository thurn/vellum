//! The report of a `deckbench` run: per agent, the tested seat's results over the games
//! recorded, and for each pair of agents, how their wins fall on the same seeds.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};
use vellum_search::ProverStats;

use super::DeckGame;
use crate::match_log::Verdict;
use crate::match_log::game::GameDecision;
use crate::match_log::stats::End;

/// The spread of the turns the tested seat won on, counted in that seat's own turns.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Turns {
    pub median: f64,
    pub q1: f64,
    pub q3: f64,
}

/// One agent's results in the tested seat.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentReport {
    pub agent: String,
    /// The games counted: those that finished, not those that crashed.
    pub games: u32,
    /// The games whose process died twice at the same decision, by name, with that decision.
    /// They are left out of every other count.
    #[serde(default)]
    pub crashed: BTreeMap<String, GameDecision>,
    pub wins: u32,
    /// The turn of each win, none if the agent won no game.
    pub win_turn: Option<Turns>,
    /// Wins on the agent's own turn 4 or earlier, and their share of its games.
    pub wins_by_turn_4: u32,
    pub share_by_turn_4: f64,
    /// How the games the agent won and the games it lost ended, by `End` name.
    pub win_ends: BTreeMap<String, u32>,
    pub loss_ends: BTreeMap<String, u32>,
    pub land_turns: u32,
    pub skipped_land_turns: u32,
    pub skipped_land_share: f64,
    /// Games in which the agent resolved a pile spell, and how many of them it won.
    pub pile_games: u32,
    pub pile_wins: u32,
    pub pile_win_share: f64,
    pub prover: ProverStats,
}

/// Two agents on the seeds both played: games each won, and the difference in wins with its
/// 95% interval.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PairReport {
    pub a: String,
    pub b: String,
    pub both: u32,
    pub only_a: u32,
    pub only_b: u32,
    pub neither: u32,
    /// `a`'s wins less `b`'s on those seeds.
    pub difference: i64,
    pub interval: [f64; 2],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Report {
    pub agents: Vec<AgentReport>,
    pub pairs: Vec<PairReport>,
}

fn share(n: u32, of: u32) -> f64 {
    if of == 0 {
        0.0
    } else {
        f64::from(n) / f64::from(of)
    }
}

/// The value at fraction `q` of the sorted `v`, interpolating between neighbours.
fn quantile(v: &[u32], q: f64) -> f64 {
    let at = q * (v.len() - 1) as f64;
    let (lo, hi) = (at.floor() as usize, at.ceil() as usize);
    f64::from(v[lo]) + (f64::from(v[hi]) - f64::from(v[lo])) * (at - at.floor())
}

/// The tested seat's own turn a game of `turns` game turns ended on: the first seat has the odd
/// turns and the second the even ones.
fn own_turn(turns: u16) -> u32 {
    u32::from(turns).div_ceil(2)
}

fn of_agent(agent: &str, all: &[&DeckGame]) -> AgentReport {
    let (crashed, games): (Vec<&DeckGame>, Vec<&DeckGame>) = all
        .iter()
        .partition(|g| g.record.outcome == Verdict::Crashed);
    let mut r = AgentReport {
        agent: agent.to_owned(),
        games: games.len() as u32,
        crashed: crashed
            .iter()
            .map(|g| {
                (
                    g.record.game.clone(),
                    g.record.crashed_at.unwrap_or_default(),
                )
            })
            .collect(),
        wins: 0,
        win_turn: None,
        wins_by_turn_4: 0,
        share_by_turn_4: 0.0,
        win_ends: BTreeMap::new(),
        loss_ends: BTreeMap::new(),
        land_turns: 0,
        skipped_land_turns: 0,
        skipped_land_share: 0.0,
        pile_games: 0,
        pile_wins: 0,
        pile_win_share: 0.0,
        prover: ProverStats::default(),
    };
    let mut turns = Vec::new();
    for g in &games {
        let won = g.record.outcome == Verdict::Win;
        if won {
            r.wins += 1;
            turns.push(own_turn(g.record.turns));
        }
        let ends = match g.record.outcome {
            Verdict::Win => Some(&mut r.win_ends),
            Verdict::Loss => Some(&mut r.loss_ends),
            _ => None,
        };
        if let (Some(ends), Some(end)) = (ends, g.record.end) {
            *ends.entry(end.name().to_owned()).or_default() += 1;
        }
        if let Some([mine, _]) = g.record.stats {
            r.land_turns += mine.land_turns;
            r.skipped_land_turns += mine.skipped_land_turns;
            if mine.pile_spells > 0 {
                r.pile_games += 1;
                r.pile_wins += u32::from(won);
            }
            if let Some(p) = mine.prover {
                r.prover = r.prover.plus(p);
            }
        }
    }
    turns.sort_unstable();
    r.wins_by_turn_4 = turns.iter().filter(|&&t| t <= 4).count() as u32;
    r.share_by_turn_4 = share(r.wins_by_turn_4, r.games);
    if !turns.is_empty() {
        r.win_turn = Some(Turns {
            median: quantile(&turns, 0.5),
            q1: quantile(&turns, 0.25),
            q3: quantile(&turns, 0.75),
        });
    }
    r.skipped_land_share = share(r.skipped_land_turns, r.land_turns);
    r.pile_win_share = share(r.pile_wins, r.pile_games);
    r
}

fn of_pair(a: &str, b: &str, games: &[DeckGame]) -> PairReport {
    // The result of each agent on each game index.
    let wins = |agent: &str| -> BTreeMap<u32, bool> {
        games
            .iter()
            .filter(|g| g.agent == agent && g.record.outcome != Verdict::Crashed)
            .map(|g| (g.record.pair, g.record.outcome == Verdict::Win))
            .collect()
    };
    let (wa, wb) = (wins(a), wins(b));
    let mut r = PairReport {
        a: a.to_owned(),
        b: b.to_owned(),
        both: 0,
        only_a: 0,
        only_b: 0,
        neither: 0,
        difference: 0,
        interval: [0.0; 2],
    };
    for (i, &won_a) in &wa {
        match (won_a, wb.get(i)) {
            (true, Some(true)) => r.both += 1,
            (true, Some(false)) => r.only_a += 1,
            (false, Some(true)) => r.only_b += 1,
            (false, Some(false)) => r.neither += 1,
            (_, None) => {}
        }
    }
    let n = f64::from(r.both + r.only_a + r.only_b + r.neither);
    r.difference = i64::from(r.only_a) - i64::from(r.only_b);
    // The difference is the sum of n paired outcomes in {-1, 0, 1}.
    let d = r.difference as f64;
    let half = if n > 1.0 {
        let mean = d / n;
        let squares = f64::from(r.only_a + r.only_b);
        let variance = (squares - n * mean * mean) / (n - 1.0);
        1.959_964 * (n * variance.max(0.0)).sqrt()
    } else {
        n
    };
    r.interval = [d - half, d + half];
    r
}

/// The report of `games`, the records of the agents `agents`.
pub fn report(agents: &[String], games: &[DeckGame]) -> Report {
    let per_agent = agents
        .iter()
        .map(|name| {
            let own: Vec<&DeckGame> = games.iter().filter(|g| &g.agent == name).collect();
            of_agent(name, &own)
        })
        .collect();
    let mut pairs = Vec::new();
    for (i, a) in agents.iter().enumerate() {
        for b in &agents[i + 1..] {
            pairs.push(of_pair(a, b, games));
        }
    }
    Report {
        agents: per_agent,
        pairs,
    }
}

impl Report {
    /// The report as text.
    pub fn text(&self) -> String {
        let mut out = String::new();
        for a in &self.agents {
            let _ = writeln!(
                out,
                "{}: {} of {} games won; by own turn 4: {} ({:.0}% of games)",
                a.agent,
                a.wins,
                a.games,
                a.wins_by_turn_4,
                100.0 * a.share_by_turn_4
            );
            if !a.crashed.is_empty() {
                let list = a
                    .crashed
                    .iter()
                    .map(|(game, at)| format!("{game} at decision {at}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                let _ = writeln!(out, "  crashed {}, not counted: {list}", a.crashed.len());
            }
            if let Some(t) = a.win_turn {
                let _ = writeln!(
                    out,
                    "  winning turn: median {}, quartiles {} to {}",
                    t.median, t.q1, t.q3
                );
            }
            let ends = |m: &BTreeMap<String, u32>| {
                End::ALL
                    .iter()
                    .map(|e| format!("{} {}", e.name(), m.get(e.name()).unwrap_or(&0)))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let _ = writeln!(out, "  won by: {}", ends(&a.win_ends));
            let _ = writeln!(out, "  lost by: {}", ends(&a.loss_ends));
            let _ = writeln!(
                out,
                "  land turns skipped: {} of {} ({:.0}%)",
                a.skipped_land_turns,
                a.land_turns,
                100.0 * a.skipped_land_share
            );
            let _ = writeln!(
                out,
                "  pile spell games: {}, won {} ({:.0}%)",
                a.pile_games,
                a.pile_wins,
                100.0 * a.pile_win_share
            );
            let p = a.prover;
            let _ = writeln!(
                out,
                "  prover: {} attempts, {} proofs, {} plans adopted, {} completed, {} steps, \
                 {} check steps, {} worlds",
                p.attempts, p.proofs, p.adopted, p.completed, p.steps, p.check_steps, p.worlds
            );
        }
        for p in &self.pairs {
            let _ = writeln!(
                out,
                "{} v {}: both won {}, only {} {}, only {} {}, neither {}; difference {:+} wins \
                 [{:.1}, {:.1}]",
                p.a,
                p.b,
                p.both,
                p.a,
                p.only_a,
                p.b,
                p.only_b,
                p.neither,
                p.difference,
                p.interval[0],
                p.interval[1]
            );
        }
        out
    }
}
