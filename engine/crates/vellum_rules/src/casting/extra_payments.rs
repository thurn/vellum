//! How many times the caster of a spell can pay an additional cost that a rule change lets them
//! pay any number of times: more mana for counters ([`super::pay_more_for_counters`]) and a
//! granted replicate ([`super::given_replicate`]).
//!
//! Implements: none. It tries each number against the total cost that the parent module determines.

use vellum_card::ModePicks;
use vellum_kernel::Number as _;
use vellum_kernel::layout::PaymentCost;

use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::life;
use crate::layout::{Layout, Queue};
use crate::state::{CastStep, Casting, State};
use crate::table::{Capability, GameTable};

use super::color_for_life;
use super::costs::{Payability, total_cost};
use super::modal;
use super::owed;
use super::steps::top;
use super::targets::costs as target_costs;

/// The greatest number of payments the caster of the spell on top of the stack can add to those
/// it remembers, where `pay_once` makes the spell in a slot remember one more. Each number is
/// tried on a copy of the game, so what lowers or raises the total cost (see CR 601.2f), the
/// targets' prices among them, applies to the extra payments as it will when the spell is paid for.
///
/// Each payment adds `life_each` Phyrexian symbols that 2 life may pay for instead of mana
/// ([`super::given_replicate::life`]): a number counts if any number of them paid with life, beside
/// the life the spell takes already, lets the rest be paid.
///
/// The question lists its answers, so a game in the smallest layout moves to a larger one where
/// they do not fit, and the largest layout offers as many as it can list.
#[cold]
#[inline(never)]
pub(super) fn most<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    life_each: u8,
    pay_once: impl Fn(&mut State<L>, L::Slot) -> Result<(), Full>,
) -> Result<L::Count, Full> {
    let Some(spell) = top(s).spell() else {
        return Ok(L::Count::ZERO);
    };
    let limit = <L::Queue<Opt<L>, OPTIONS> as Queue<_>>::CAPACITY
        .saturating_sub(1)
        .min(usize::from(u16::MAX)) as u64;
    let affordable = if life_each > 0 {
        affordable_symbols(s, t, c)
    } else {
        0
    };
    let mut trial = s.clone();
    let mut paid = 0;
    // The fewest symbols paid with life that let the payments tried so far be paid. One more
    // payment never needs fewer.
    let mut by_life = 0;
    let too_many = 'tried: loop {
        if let Err(full) = pay_once(&mut trial, spell.slot) {
            break full;
        }
        let symbols = if life_each > 0 {
            let times = trial.granted_replicate_total(spell.slot);
            times.saturating_mul(life_each.into())
        } else {
            0
        };
        let payable = loop {
            let chosen = paying_life(c, by_life)?;
            let cost = match total_cost(&trial, t, top(&trial), &chosen) {
                Ok(cost) => cost,
                Err(full) => break 'tried full,
            };
            if covers(&trial, t, &chosen, cost)? {
                break true;
            }
            if by_life >= affordable || u64::from(by_life) >= symbols {
                break false;
            }
            by_life += 1;
            trial.set_granted_replicate_life(spell.slot, by_life)?;
        };
        if !payable {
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

/// How many of the `symbols` Phyrexian symbols that the granted replicate payments of the spell on
/// top of the stack add can be paid with life, so that the caster can pay the rest of its cost:
/// each number that works, from the least.
#[cold]
#[inline(never)]
pub(super) fn life_choices<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    symbols: u64,
) -> Result<Vec<u8>, Full> {
    let Some(spell) = top(s).spell() else {
        return Ok(Vec::new());
    };
    let most = symbols.min(affordable_symbols(s, t, c).into());
    let mut trial = s.clone();
    let mut out = Vec::new();
    for n in (0..=u8::MAX).take_while(|&n| u64::from(n) <= most) {
        if n > 0 {
            trial.set_granted_replicate_life(spell.slot, n)?;
        }
        let chosen = paying_life(c, n)?;
        let cost = total_cost(&trial, t, top(&trial), &chosen)?;
        if covers(&trial, t, &chosen, cost)? {
            out.push(n);
        }
    }
    Ok(out)
}

/// The most symbols the caster has the life for, 2 each, beside the life the spell takes already
/// (see CR 119.4), none where a rule keeps them from paying life to cast it.
fn affordable_symbols<L: Layout>(s: &State<L>, t: &GameTable, c: &Casting<L>) -> u8 {
    if !life::pays_to_cast(s, t, c.player) {
        return 0;
    }
    let beside = owed::beside(s, t, top(s), c);
    color_for_life::most(s, t, c.player, u64::MAX, beside)
}

/// `c` owing 2 life for each of `symbols` symbols more.
pub(super) fn paying_life<L: Layout>(c: &Casting<L>, symbols: u8) -> Result<Casting<L>, Full> {
    let target_life = (symbols.checked_mul(2))
        .and_then(|life| c.target_life.checked_add(life))
        .ok_or_else(Full::here)?;
    Ok(Casting { target_life, ..*c })
}

/// Whether the caster can pay `cost`, the total cost of the spell on top of the stack, with some
/// targets and some mode, as `c` has chosen the rest.
fn covers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    cost: PaymentCost<L>,
) -> Result<bool, Full> {
    let chosen = Casting {
        step: CastStep::TargetCount,
        ..*c
    };
    let entry = top(s);
    let payability = Payability::of(s, t, entry);
    Ok(
        target_costs::covers(s, t, &chosen, entry, &payability, cost)?
            && leaves_a_mode(s, t, &chosen)?,
    )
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
