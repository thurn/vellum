//! Counters that a spell's caster removes for a lower cost: "As an additional cost to cast this
//! spell, you may remove any number of +1/+1 counters from among creatures you control. This spell
//! costs {2} less to cast for each counter removed this way."
//! ([`CastingOption::RemoveCountersForReduction`]).
//!
//! The caster announces how many (see CR 601.2b), as they do how often a replicate cost is paid
//! ([`super::replicate`]), and the count is locked in with the total cost it lowers (see CR
//! 601.2f). `parts::squad` then takes that many counters, picked one at a time, once the mana is
//! paid, and until then the mana abilities must leave them (see CR 601.2h).
//!
//! Implements: none. Prices and bounds the additional cost that `replicate` announces.

use vellum_kernel::Number as _;

use crate::card::{CastingOption, Face};
use crate::decision::Refusal;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{CastStep, Casting, StackEntry, State};
use crate::table::GameTable;

use super::costs::{Payability, total_cost};
use super::parts;
use super::targets::costs as target_costs;

/// The generic mana that each counter removed takes off the cost of `face`, if it has such a cost.
pub(super) fn each(face: &Face) -> Option<u8> {
    face.casting.iter().find_map(|option| {
        if let CastingOption::RemoveCountersForReduction { generic, .. } = *option {
            Some(generic)
        } else {
            None
        }
    })
}

/// The generic mana that removing `count` counters takes off the cost of `face`: none for a face
/// whose repeated cost is another.
pub(super) fn taken_off(face: &Face, count: u64) -> u64 {
    u64::from(each(face).unwrap_or(0)).saturating_mul(count)
}

/// The numbers of counters whose removal leaves the spell `entry` payable, least first. Zero is not
/// among them where the full cost is too much. Nor is a number that the mana abilities the rest of
/// the cost needs would not leave: a creature that removes its own +1/+1 counter for mana can't
/// give the same counter up here ([CR 118.3]): "A player can't pay a cost without having the
/// necessary resources to pay it fully."
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
pub(super) fn counts<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
) -> Result<Vec<L::Count>, Full> {
    let most = parts::squad::max_repetitions(s, t, entry)?.unwrap_or(0);
    let payability = Payability::of(s, t, entry);
    let mut counts = Vec::new();
    for count in 0..=most {
        let replicates = L::Count::try_from_u64(count).ok_or_else(Full::here)?;
        let chosen = Casting {
            step: CastStep::TargetCount,
            replicates,
            ..*c
        };
        let cost = total_cost(s, t, entry, &chosen)?;
        // The object of an emerge or harmonize cost is chosen afterwards and lowers the cost too.
        if target_costs::covers(s, t, &chosen, entry, &payability, cost)?
            || super::reduced::pays(s, t, &chosen, entry, 0)?
        {
            counts.push(replicates);
        }
    }
    Ok(counts)
}

/// Why a spell that costs `each` less for every counter removed can't be cast, if it can't be with
/// any number of them up to `most`. `tries` says why it can't with the generic mana that many take off,
/// where the mana abilities must leave its second argument of them.
#[cold]
#[inline(never)]
pub(super) fn refusal<L: Layout>(
    each: u8,
    most: u64,
    tries: &dyn Fn(u64, u64) -> Option<Refusal<L>>,
) -> Option<Refusal<L>> {
    let less = |count: u64| u64::from(each).saturating_mul(count);
    // Where the most taken off is still too little with every counter left to the mana abilities,
    // no number of them is enough.
    if let Some(refused) = tries(less(most), 0) {
        return Some(refused);
    }
    let mut refused = None;
    for count in (0..=most).rev() {
        refused = Some(tries(less(count), count)?);
    }
    refused
}
