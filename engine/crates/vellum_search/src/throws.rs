//! How the AI throws a card onto the battlefield ([`Effect::Throw`]): whose permanents it
//! throws at, and which card and which of [`AIMS`] on that player's mat.
//!
//! A throw asks up to three questions while it resolves (a player, a card on their mat and
//! an aim), and where the card lands is random. Search would need many visits to tell two
//! aims apart, so it never compares them: [`answer`] works out the best aim directly, and
//! each search takes its answer both for the real decision and inside its trees.
//!
//! The best aim is the one whose landings are worth most on average ([`gain`]) over a fixed
//! set of [`THROWS`] throws, which make the same errors at every aim. Moving the aim by a
//! whole cell moves the landing by exactly a cell, so how often each neighboring cell is
//! touched is counted once for each aim ([`REACH`]) and holds for every card on every mat.
//!
//! Rollouts throw more simply ([`crate::rollout`]): at the center of the most valuable card.

use std::cell::Cell;
use std::sync::LazyLock;

use vellum_engine::card::throw::{AIMS, Mat, aimed, land, touched};
use vellum_engine::card::{
    Ability, Amount, Behavior, Effect, Keywords, Objects, Part, Purpose, Recipients, Throw, Words,
};
use vellum_engine::rng::SplitMix64;
use vellum_engine::{
    Bitboard, Choice, Decision, GameTable, Layout, Observation, Opt, Seat, throw_mat,
};

use crate::rollout::{Policy, RolloutPolicy};

/// The throws each aim is judged by.
const THROWS: u32 = 64;

/// The seed of those throws' errors.
const ERRORS: u64 = 64;

/// A cell a throw can touch, by its distance from the cell aimed at, and how many of the
/// [`THROWS`] throws touch it.
struct Touch {
    columns: i32,
    rows: i32,
    throws: i64,
}

/// For each of [`AIMS`], the cells the [`THROWS`] throws touch.
static REACH: LazyLock<[Vec<Touch>; AIMS.len()]> = LazyLock::new(|| {
    /// The sides of a mat whose middle cell is too far from the edge for a throw to miss it.
    const SIDE: u16 = 31;
    let mat = Mat {
        cards: SIDE * SIDE,
        columns: SIDE,
    };
    AIMS.map(|aim| {
        let mut errors = SplitMix64::new(ERRORS);
        let mut counts = vec![0; usize::from(mat.cards)];
        for _ in 0..THROWS {
            let release = aimed(&mat, mat.cards / 2, aim, || errors.next_u64());
            for cell in touched(&mat, &land(release.clamped(&mat))) {
                counts[usize::from(cell)] += 1;
            }
        }
        let from_middle = |i: u16| i32::from(i) - i32::from(SIDE / 2);
        (0..mat.cards)
            .zip(counts)
            .filter(|&(_, throws)| throws > 0)
            .map(|(cell, throws)| Touch {
                columns: from_middle(cell % SIDE),
                rows: from_middle(cell / SIDE),
                throws,
            })
            .collect()
    })
});

/// What a throw's instructions do to a permanent it touches, as far as [`gain`] counts it.
#[derive(Clone, Copy, Default)]
struct Hit {
    destroys: bool,
    /// Takes them from the battlefield without destroying them.
    removes: bool,
    damage: i64,
    taps: bool,
}

impl Hit {
    fn of<L: Layout>(p: &Policy<'_, L>, throw: &Throw, slot: L::Slot) -> Hit {
        let hit = Cell::new(Hit::default());
        for effect in throw.hit {
            effect.any(&|instruction| {
                let mut h = hit.get();
                match *instruction {
                    Effect::Destroy { objects, .. } => h.destroys |= reaches(p, objects, slot),
                    Effect::Exile(objects)
                    | Effect::ReturnToHand(objects)
                    | Effect::PutIntoLibrary { objects, .. } => {
                        h.removes |= reaches(p, objects, slot);
                    }
                    Effect::DealDamage {
                        to: Recipients::Permanents(objects),
                        amount: Amount::Fixed(n),
                    } if reaches(p, objects, slot) => h.damage += i64::from(n),
                    // The creatures tapped may be a narrower group than those touched, as
                    // those that were dealt damage this way.
                    Effect::Tap(_) => h.taps = true,
                    _ => {}
                }
                hit.set(h);
                false
            });
        }
        hit.get()
    }
}

/// Whether `objects`, in an instruction that sees the permanents touched as
/// [`Objects::Those`], takes in the one in `slot` if it is touched.
fn reaches<L: Layout>(p: &Policy<'_, L>, objects: Objects, slot: L::Slot) -> bool {
    match objects {
        Objects::Those => true,
        Objects::Matching(&among, filter) => {
            reaches(p, among, slot) && p.obs.matches(p.t, &filter, slot, &Words::NONE)
        }
        _ => false,
    }
}

/// The throw among an ability's instructions, if it has one.
pub(crate) fn throw_of(ability: &Ability) -> Option<&'static Throw> {
    let Behavior::Data(effect) = ability.body() else {
        return None;
    };
    let found = Cell::new(None);
    effect.any(&|instruction| {
        if let Effect::Throw(throw) = *instruction {
            found.set(Some(throw));
        }
        found.get().is_some()
    });
    found.get()
}

/// What touching the permanent in `slot` with `source`, by `throw`, takes from its
/// controller, in tenths of a point of value: all of its value if it leaves the battlefield
/// or dies, one tenth if the throw only taps it, and nothing if it stays as it was. A creature
/// with protection from the source is dealt no damage, nor is it then tapped for being dealt
/// damage. A permanent worth nothing to the policy counts as one point, so that destroying an
/// opponent's is better than missing it.
fn gain<L: Layout>(p: &Policy<'_, L>, throw: &Throw, source: L::Slot, slot: L::Slot) -> i64 {
    let hit = Hit::of(p, throw, slot);
    let shielded = || vellum_engine::protected_from_source(p.obs.shown(), p.t, slot, source);
    let hit = if hit.damage > 0 && shielded() {
        Hit {
            damage: 0,
            taps: false,
            ..hit
        }
    } else {
        hit
    };
    let value = i64::from(p.value(slot).max(1));
    let creature = p.creature(slot);
    let dies = (hit.destroys || (hit.damage > 0 && creature && hit.damage >= p.left_to_kill(slot)))
        && !(p.obs.derived(slot).keywords).contains(Keywords::INDESTRUCTIBLE);
    if hit.removes || dies {
        10 * value
    } else if hit.taps && creature && !p.obs.object(slot).is_tapped() {
        value
    } else {
        0
    }
}

impl<L: Layout> Policy<'_, L> {
    /// Whether an opponent controls a permanent that `ability`'s throw of `source` could hit
    /// and that is worth a removal spell, as the target of a removal spell must be
    /// ([`Policy::worth_targeting`]).
    #[cold]
    #[inline(never)]
    pub(crate) fn worth_throwing(&self, source: L::Slot, ability: &Ability) -> bool {
        let Some(throw) = throw_of(ability) else {
            return true;
        };
        let least = 10 * i64::from(self.weights.removal_min);
        self.obs.battlefield().iter().any(|&slot| {
            self.obs.controller(slot) != self.me
                && (self.obs).matches(self.t, &throw.onto, slot, &Words::NONE)
                && gain(self, throw, source, slot) >= least
        })
    }
}

/// Whether `d` may be one of a throw's questions. The player whose mat it is may be asked for
/// by another effect too, which [`answer`] tells apart.
#[inline]
pub(crate) fn may_ask<L: Layout>(d: &Decision<L>) -> bool {
    match d.prompt.purpose {
        Purpose::Throw => true,
        Purpose::ChoosePlayer => !d.about.is_empty(),
        _ => false,
    }
}

/// The answer to `d` if it is one of a throw's questions, and none for any other decision.
/// `observe` gives the position its decider sees, in which the throw is resolving.
///
/// The decider's own mat is never chosen while another player can be: a player with nothing
/// to hit costs the decider nothing, and their own permanents would.
#[inline]
pub(crate) fn answer<'a, L: Layout>(
    policy: &RolloutPolicy,
    t: &GameTable,
    d: &Decision<L>,
    observe: impl FnOnce() -> Observation<'a, L>,
) -> Option<Choice> {
    if !may_ask(d) {
        return None;
    }
    best_throw(policy, t, d, observe())
}

#[cold]
#[inline(never)]
fn best_throw<L: Layout>(
    policy: &RolloutPolicy,
    t: &GameTable,
    d: &Decision<L>,
    obs: Observation<'_, L>,
) -> Option<Choice> {
    let entry = obs.resolving_entry()?;
    let source = entry.object()?.slot;
    let throw = throw_of(entry.ability_in(t)?)?;
    // A player who makes another's choices throws for themself.
    let p = policy.view(t, obs, d.decider, false);
    let best = |candidates: Bitboard<L::Slot>| {
        let mat = throw_mat(obs.shown(), t, candidates);
        let gains = mat
            .iter()
            .map(|&slot| {
                let gain = gain(&p, throw, source, slot);
                if obs.controller(slot) == d.decider {
                    -gain
                } else {
                    gain
                }
            })
            .collect::<Vec<_>>();
        best_aim(&gains).map(|(total, cell, aim)| (total, mat[cell], aim))
    };
    if d.prompt.purpose == Purpose::ChoosePlayer {
        // The question is about every permanent that has a place on some player's mat.
        // Another player this ability asks for is about something else.
        let words = obs.words_of(source);
        if !(d.about).all(|slot| obs.matches(t, &throw.onto, slot, &words)) {
            return None;
        }
        let worth = |seat: Seat| {
            let mat = d.about.filter(|slot| obs.controller(slot) == seat);
            (seat != d.decider, best(mat).map_or(0, |(total, ..)| total))
        };
        return first_best(d, |c| match d.candidates.option(c) {
            Some(Opt::Player(seat)) => Some(worth(seat)),
            _ => None,
        });
    }
    // The aim's question does not say which card was picked. It was this function's pick, on
    // the same mat, or the only card there.
    let mat = match d.prompt.part {
        Part::Aim => d.about,
        _ => d.object_candidates().collect(),
    };
    let (_, slot, aim) = best(mat)?;
    first_best(d, |c| {
        Some(match d.prompt.part {
            Part::Aim => usize::from(c.index()) == aim,
            _ => d.candidates.object(c) == Some(slot),
        })
    })
}

/// The first of `d`'s candidates that `score` puts highest.
fn first_best<L: Layout, S: PartialOrd>(
    d: &Decision<L>,
    score: impl Fn(Choice) -> Option<S>,
) -> Option<Choice> {
    let mut best: Option<(S, Choice)> = None;
    for c in (0..d.len()).map(Choice::at) {
        if let Some(s) = score(c)
            && best.as_ref().is_none_or(|(top, _)| s > *top)
        {
            best = Some((s, c));
        }
    }
    best.map(|(_, c)| c)
}

/// The best place to aim on a mat whose cards are worth `gains` to hit, in mat order: what
/// [`THROWS`] throws there gain in all, the cell and the index in [`AIMS`], the first of
/// equals. None for a mat with no cards.
fn best_aim(gains: &[i64]) -> Option<(i64, usize, usize)> {
    let cards = i32::try_from(gains.len()).ok()?;
    let columns = i32::from(Mat::new(u16::try_from(gains.len()).ok()?).columns);
    let mut best: Option<(i64, usize, usize)> = None;
    for cell in 0..cards {
        for (aim, reach) in REACH.iter().enumerate() {
            let total = reach
                .iter()
                .filter_map(|touch| {
                    let column = cell % columns + touch.columns;
                    let index = (cell / columns + touch.rows) * columns + column;
                    let gain = gains.get(usize::try_from(index).ok()?)?;
                    (0..columns)
                        .contains(&column)
                        .then_some(touch.throws * gain)
                })
                .sum();
            if best.is_none_or(|(top, ..)| total > top) {
                best = Some((total, cell as usize, aim));
            }
        }
    }
    best
}
