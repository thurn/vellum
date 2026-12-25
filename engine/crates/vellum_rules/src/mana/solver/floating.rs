//! Comparing payment plans that leave floating mana.
//!
//! Implements: none. Compares plans without changing the game.

use vellum_kernel::UnsignedNumber;

use crate::card::ManaCost;
use crate::layout::{Layout, Queue, Table};

use super::{KINDS, Plan, PlanRef, Plans, Sources, Supply};

/// Whether plan `p` taps sources only to leave mana floating that they would make as well
/// left untapped, as plan `q` leaves them: `q` taps some of what `p` taps, sacrifices no more,
/// and leaves less floating, by mana the sources `p` taps beyond it could make. A player who
/// floated {R} from a Mountain pays a Lightning Bolt with it, not with their other Mountain,
/// so `p` is dominated (§10) and never offered or taken: mana floats only until the step
/// ends, and an untapped source makes it whenever its controller next has priority.
///
/// - [CR 106.4](https://yawgatog.com/resources/magic-rules/#R1064): "Each player's mana pool
///   empties at the end of each step and phase".
/// - see [CR 605.3a](https://yawgatog.com/resources/magic-rules/#R6053a): "A player may activate
///   an activated mana ability whenever they have priority".
fn floats_for_nothing<L: Layout>(
    sources: &Sources<L>,
    p: &Plan<L>,
    q: &Plan<L>,
    total: u64,
) -> bool {
    if p == q
        || p.colors != q.colors
        || p.sequence.is_some()
        || q.sequence.is_some()
        || q.taps.iter().zip(p.taps.iter()).any(|(a, b)| a > b)
        || q.left.iter().zip(&p.left).any(|(a, b)| a > b)
        || sources.sacrificed(PlanRef::plain(q)) > sources.sacrificed(PlanRef::plain(p))
        // More of the mana a spell counts by what made it is something.
        || sources.counted(PlanRef::plain(p), total) > sources.counted(PlanRef::plain(q), total)
        || (sources.has_memory()
            && (p.remembered != q.remembered
                || sources.rides(PlanRef::plain(p)) != sources.rides(PlanRef::plain(q))))
    {
        return false;
    }
    let mut extra = Supply::<L>::NONE;
    for (i, c) in sources.classes().iter().enumerate() {
        extra.add(
            c.kinds,
            (u16::from(c.amount) * u16::from(p.taps[i] - q.taps[i])).into(),
        );
    }
    let mut more = [0; KINDS];
    for (m, (&a, &b)) in more.iter_mut().zip(p.left.iter().zip(&q.left)) {
        // A plan only dominates if the extra sources can make its floating remainder.
        let Ok(delta) = u8::try_from((a - b).to_u64()) else {
            return false;
        };
        *m = delta;
    }
    extra.pays(ManaCost::new(0, more))
}

/// What [`drop_floating_for_nothing`] screens a pair of plans by.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
struct Key {
    /// How many sources the plan taps.
    taps: u32,
    /// The mana it leaves floating, by kind.
    left: [u64; KINDS],
    /// The least of each kind that a plan which dominates this one leaves.
    least: [u64; KINDS],
}

/// Drops from `plans` each plan that another dominates by tapping sources only to leave mana
/// floating ([`floats_for_nothing`]). Each pair is screened first by conditions that function
/// needs and that are cheap to test on numbers computed once per plan: the other plan taps
/// fewer sources in all, and of each kind it leaves no more floating, and no less than this
/// plan leaves without all that its taps could make of that kind. With a dozen mana floating, a
/// cost offers thousands of plans that differ in which of it they spend, and comparing every
/// pair in full took half a second for each payment the engine looked at.
///
/// Two plans that tap as many sources, each no more of any class, tap the same ones. They leave
/// the same mana only if they are one outcome, which the search lists once.
pub(super) fn drop_floating_for_nothing<L: Layout>(
    sources: &Sources<L>,
    plans: &mut Plans<L>,
    total: u64,
) {
    let entries = plans.entries.as_slice();
    // Of the same capacity as `entries`, so that a game in `Small` allocates nothing here.
    let mut keys: L::Queue<Key, 64> = Default::default();
    for p in entries {
        let left = p.left.map(UnsignedNumber::to_u64);
        let mut least = left;
        for (c, &taps) in sources.classes().iter().zip(p.taps.iter()) {
            let made = u64::from(c.amount) * u64::from(taps);
            for (kind, least) in least.iter_mut().enumerate() {
                if c.kinds & (1 << kind) != 0 {
                    // The least a plan can leave of a kind is none.
                    *least = least.saturating_sub(made);
                }
            }
        }
        let taps = p.taps.iter().map(|&n| u32::from(n)).sum();
        keys.push_bounded(Key { taps, left, least });
    }
    let mut dominated: L::Queue<bool, 64> = Default::default();
    for (p, key) in entries.iter().zip(keys.iter()) {
        dominated.push_bounded(entries.iter().zip(keys.iter()).any(|(q, other)| {
            other.taps < key.taps
                && (other.left.iter().zip(&key.left)).all(|(a, b)| a <= b)
                && (other.left.iter().zip(&key.least)).all(|(a, b)| a >= b)
                && floats_for_nothing(sources, p, q, total)
        }));
    }
    let mut dominated = dominated.iter();
    plans
        .entries
        .retain(|_| !*dominated.next().expect("a flag for each plan"));
}
