//! A long run of resolutions plays faster as it goes on. When many triggered abilities resolve
//! one after another, Arena shows the first ones at its usual pace and the rest quicker, so a
//! long chain is over soon: a lone Glaring Fleshraker trigger takes about 2 s to resolve
//! (`FHDdnadkX70` 12:00), and each of ten storm copies of Tendrils of Agony about 1.2 to
//! 1.5 s (`3SEgIYXJgdQ` 18:25 to 18:38; `_R14oAqrau4` 4:32 to 4:37 about 1.1 s each). The
//! client keeps a [`Chain`] for the seat it shows and plays each script's timings through it.
//!
//! The rate comes from the `vanish` verb's `chain` in `data/ui-conventions.json`: the first
//! `after` resolutions of a run play as timed, and each one after that makes every step that
//! follows `step` times faster again, up to `most` times. A spell cast or a new step of the turn
//! starts a new run.
//!
//! The coins that one ability flips one after another speed up in the same way: each flip after
//! the first `after` plays `step` times faster again than the one before it. Only the flips do,
//! so what the ability does next plays at the pace its run of resolutions has reached.

use serde::Deserialize;

use super::conventions::Conventions;
use super::{Room, StepTiming};
use crate::protocol::{Why, ZoneName};
use crate::script::{Act, Fact, Notice, Script, Subject};

/// How a run of resolutions speeds up (the `vanish` verb's `chain` in the data).
#[derive(Clone, Copy, Debug, Deserialize)]
pub(crate) struct Pace {
    /// How many resolutions of a run play as timed.
    pub after: u32,
    /// How much faster each resolution after those makes the steps that follow it.
    pub step: f64,
    /// The fastest a run plays, as a multiple of the timed pace.
    pub most: f64,
}

impl Pace {
    /// How many times faster than timed a step plays once `played` abilities of its run
    /// have resolved, or `played` coins of its run have been flipped.
    fn rate(self, played: u32) -> f64 {
        if played < self.after {
            return 1.0;
        }
        (1.0 + self.step * f64::from(played - self.after + 1)).min(self.most)
    }
}

/// How many abilities have resolved one after another on a screen, since the last spell was
/// cast or step of the turn began, and how many coins the ability resolving now has flipped.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Chain {
    resolved: u32,
    /// The ability or spell that flipped the latest coin, and its flips so far.
    flips: Option<(Subject, u32)>,
}

impl Chain {
    /// The timings `script`'s steps play with in this chain, from `timings`, the ones it was
    /// sent, and counts the abilities it resolves. Each step's times are divided by the rate
    /// its run has reached as it begins. None when every step plays as sent.
    pub fn quicken(&mut self, script: &Script, timings: &[StepTiming]) -> Option<Vec<StepTiming>> {
        let pace = Conventions::get().chain();
        if script.reset.is_some() {
            *self = Self::default();
        }
        let mut quickened: Option<Vec<StepTiming>> = None;
        for (at, step) in script.beats.iter().flatten().enumerate() {
            match &step.act {
                Act::Fly { from, object, .. }
                    if object.zone == ZoneName::Stack && *from != ZoneName::Stack =>
                {
                    self.resolved = 0;
                }
                Act::Set {
                    fact: Fact::Turn { .. },
                } => self.resolved = 0,
                _ => {}
            }
            let mut rate = pace.rate(self.resolved);
            if let Act::Announce {
                notice: Notice::Coin { .. } | Notice::CoinFace { .. },
            } = step.act
            {
                let flipped = self.flip(step.cause);
                rate = rate.max(pace.rate(flipped));
            }
            if rate > 1.0 && at < timings.len() {
                let quick = quickened.get_or_insert_with(|| timings.to_vec());
                faster(&mut quick[at], rate);
            }
            if let Act::Vanish {
                subject: Subject::Ability { .. },
                why: Why::Resolve,
                ..
            } = step.act
            {
                self.resolved += 1;
                self.flips = None;
            }
        }
        quickened
    }

    /// Counts a coin that `cause` flipped, and returns how many it had flipped before this one.
    /// A coin with no cause is a run of its own.
    fn flip(&mut self, cause: Option<Subject>) -> u32 {
        let before = match self.flips {
            Some((by, flips)) if cause == Some(by) => flips,
            _ => 0,
        };
        self.flips = cause.map(|cause| (cause, before + 1));
        before
    }
}

/// Plays `timing` `rate` times faster: every length of time it holds, and its effects', is
/// divided by `rate` and kept to whole milliseconds, as the data's are, so that a client's clock
/// plays it exactly. Its phases are shares of the step, and stay.
fn faster(timing: &mut StepTiming, rate: f64) {
    let quick = |ms: &mut f64| *ms = (*ms / rate).round();
    quick(&mut timing.duration);
    quick(&mut timing.delay);
    quick(&mut timing.stagger);
    for ms in [&mut timing.each, &mut timing.hold, &mut timing.closes]
        .into_iter()
        .flatten()
    {
        quick(ms);
    }
    if let Room::For { ms } = &mut timing.room {
        quick(ms);
    }
    for effect in &mut timing.effects {
        quick(&mut effect.delay);
        if let Some(ms) = &mut effect.duration {
            quick(ms);
        }
    }
}

// Times compared exactly are whole milliseconds, copied or divided and rounded, never summed.
#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::Chain;
    use crate::protocol::{ObjectId, Side, Why, ZoneName};
    use crate::script::timing::tests::{card, vanish};
    use crate::script::{Act, Notice, Script, Step, StepTiming, Subject, Tally};
    use crate::testing::timing;

    fn step(act: Act) -> Step {
        Step { act, cause: None }
    }

    /// One ability resolving: its damage counted, then the ability gone.
    fn resolution(id: u32) -> Vec<Vec<Step>> {
        let count = Act::Count {
            tally: Tally::Life {
                player: Side::OPPONENT,
                life: 10,
            },
        };
        let gone = vanish(Subject::Ability { id }, Why::Resolve, None);
        vec![vec![step(count)], vec![step(gone)]]
    }

    fn script(beats: Vec<Vec<Step>>) -> (Script, Vec<StepTiming>) {
        let timings = vec![timing(600.0); beats.iter().map(Vec::len).sum()];
        let script = Script {
            reset: None,
            beats,
            timing: timings.clone(),
        };
        (script, timings)
    }

    /// The count step of each of `n` resolutions, in one script, as `chain` plays them.
    fn counts(chain: &mut Chain, n: u32) -> Vec<f64> {
        let (script, timings) = script((0..n).flat_map(resolution).collect());
        let played = chain.quicken(&script, &timings).unwrap_or(timings);
        played.iter().step_by(2).map(|t| t.duration).collect()
    }

    /// Two resolutions in a row play as timed; from the third, each plays faster than the one
    /// before, up to the data's fastest.
    #[test]
    fn a_long_run_of_resolutions_speeds_up() {
        let (two, timings) = script((0..2).flat_map(resolution).collect());
        assert_eq!(Chain::default().quicken(&two, &timings), None);
        let durations = counts(&mut Chain::default(), 8);
        assert_eq!(durations[..2], [600.0, 600.0]);
        assert!(durations.windows(2).skip(1).take(3).all(|w| w[1] < w[0]));
        assert_eq!(durations[6], durations[7]);
        assert_eq!(durations[7], 300.0);
    }

    /// The run carries from one script to the next, and a spell cast starts a new one.
    #[test]
    fn a_run_carries_across_scripts_until_a_spell_is_cast() {
        let mut chain = Chain::default();
        counts(&mut chain, 3);
        assert!(counts(&mut chain, 1)[0] < 600.0);
        let cast = Act::Fly {
            from: ZoneName::Hand,
            why: Why::Cast,
            object: card(9, ZoneName::Stack, Side::OPPONENT),
            at: None,
            item: None,
            origin: None,
        };
        let (cast, timings) = script(vec![vec![step(cast)]]);
        assert_eq!(chain.quicken(&cast, &timings), None);
        assert_eq!(counts(&mut chain, 2), [600.0, 600.0]);
    }

    /// `n` coins that the ability `id` flips, a beat for each.
    fn flips(id: u32, n: u32) -> Vec<Vec<Step>> {
        let flip = |i| Step {
            act: Act::Announce {
                notice: Notice::Coin {
                    player: Side::YOU,
                    won: i + 1 < n,
                    source: ObjectId(1),
                },
            },
            cause: Some(Subject::Ability { id }),
        };
        (0..n).map(|i| vec![flip(i)]).collect()
    }

    /// How long each step of `beats` plays, as `chain` plays them.
    fn durations(chain: &mut Chain, beats: Vec<Vec<Step>>) -> Vec<f64> {
        let (script, timings) = script(beats);
        let played = chain.quicken(&script, &timings).unwrap_or(timings);
        played.iter().map(|t| t.duration).collect()
    }

    /// The third coin of a run and each one after it plays faster than the one before, up to twice
    /// the usual pace. A question between two flips, which splits the run between two scripts,
    /// starts no new run.
    #[test]
    fn a_long_run_of_flips_speeds_up() {
        let expected = [600.0, 600.0, 480.0, 400.0, 343.0, 300.0, 300.0];
        assert_eq!(durations(&mut Chain::default(), flips(1, 7)), expected);
        let mut chain = Chain::default();
        assert_eq!(durations(&mut chain, flips(1, 3)), expected[..3]);
        assert_eq!(durations(&mut chain, flips(1, 4)), expected[3..]);
    }

    /// The next ability's flips are a run of their own, and what follows a run plays as timed.
    #[test]
    fn each_abilitys_flips_are_a_run() {
        let mut beats = flips(1, 4);
        beats.extend(resolution(1));
        beats.extend(flips(2, 3));
        assert_eq!(
            durations(&mut Chain::default(), beats),
            [
                600.0, 600.0, 480.0, 400.0, 600.0, 600.0, 600.0, 600.0, 480.0
            ]
        );
    }
}
