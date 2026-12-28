//! How many times the caster of a spell can pay an additional cost that a rule change lets them
//! pay any number of times: more mana for counters ([`super::pay_more_for_counters`]) and a
//! granted replicate ([`super::given_replicate`]).
//!
//! Implements: none. It tries each number against the total cost that the parent module determines.

use vellum_card::ModePicks;
use vellum_kernel::Number as _;

use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::state::{CastStep, Casting, State};
use crate::table::{Capability, GameTable};

use super::costs::{Payability, total_cost};
use super::modal;
use super::steps::top;
use super::targets::costs as target_costs;

/// Says whether the caster can pay for the spell on top of a copy of the game, which it may have
/// remember other choices that let them.
type Pays<'a, L> = &'a mut dyn FnMut(&mut State<L>, &Casting<L>) -> Result<bool, Full>;

/// The greatest number of payments the caster of the spell on top of the stack can add to those
/// it remembers. `pay_once` makes the spell in a slot remember one more, and `pays` says whether the
/// caster can then pay for the spell ([`payable`], or a check that also tries other choices). Each
/// number is tried on a copy of the game, so what lowers or raises the total cost (see CR 601.2f), the
/// targets' prices among them, applies to the extra payments as it will when the spell is paid for.
///
/// The question lists its answers, so a game in the smallest layout moves to a larger one where
/// they do not fit, and the largest layout offers as many as it can list.
#[cold]
#[inline(never)]
pub(super) fn most<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    pay_once: impl Fn(&mut State<L>, L::Slot) -> Result<(), Full>,
    pays: Pays<'_, L>,
) -> Result<L::Count, Full> {
    let Some(spell) = top(s).spell() else {
        return Ok(L::Count::ZERO);
    };
    let chosen = announced(c);
    let limit = <L::Queue<Opt<L>, OPTIONS> as Queue<_>>::CAPACITY
        .saturating_sub(1)
        .min(usize::from(u16::MAX)) as u64;
    let mut trial = s.clone();
    let mut paid = 0;
    let too_many = loop {
        if let Err(full) = pay_once(&mut trial, spell.slot) {
            break full;
        }
        // A total too large for the layout ends the search as a number too large to list does.
        if let Err(full) = total_cost(&trial, t, top(&trial), &chosen) {
            break full;
        }
        if !pays(&mut trial, &chosen)? {
            return L::Count::try_from_u64(paid).ok_or_else(Full::here);
        }
        if paid == limit {
            break Full::here();
        }
        paid += 1;
    };
    if size_of::<L::Count>() == 1 {
        Err(too_many)
    } else {
        L::Count::try_from_u64(paid).ok_or_else(Full::here)
    }
}

/// The casting `c` as it is once these payments are announced, for its total cost to be tried.
pub(super) fn announced<L: Layout>(c: &Casting<L>) -> Casting<L> {
    Casting {
        step: CastStep::TargetCount,
        ..*c
    }
}

/// Whether the caster can pay for the spell on top of the stack, as `c` chose and with the payments it
/// remembers, for some legal targets and with a mode left to choose.
pub(super) fn payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<bool, Full> {
    let entry = top(s);
    let cost = total_cost(s, t, entry, c)?;
    let payability = Payability::of(s, t, entry);
    Ok(target_costs::covers(s, t, c, entry, &payability, cost)? && leaves_a_mode(s, t, c)?)
}

/// Whether the spell on top of the stack has a mode that its caster can still pay for, where its
/// modes have costs, as those of a spree spell do: the total cost before any is chosen lacks them.
fn leaves_a_mode<L: Layout>(s: &State<L>, t: &GameTable, c: &Casting<L>) -> Result<bool, Full> {
    if !t.can(Capability::CostedModes)
        || !modal::definition(t, top(s)).is_some_and(vellum_card::Modal::has_mode_costs)
    {
        return Ok(true);
    }
    let asked = modal::decision(s, t, c, ModePicks::default())?;
    Ok((asked.candidates.options()).any(|option| matches!(option, Opt::Number(_))))
}
