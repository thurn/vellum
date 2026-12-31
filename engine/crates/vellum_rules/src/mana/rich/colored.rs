//! What a sequence plan spends on the cost where some of its mana can't pay generic mana.
//!
//! Implements: none. The parent module makes the plans.
//!
//! [`super::super::colored`] says what such mana pays.

use super::super::colored::{Colored, each_covered, made_colored};
use super::super::sources::Sources;
use super::payability::exact_concrete_spend;
use super::walk::{Chosen, after_restricted_for};
use super::{KINDS, Step};
use crate::card::ManaCost;
use crate::fixed::Full;
use crate::layout::Layout;

/// How a plan pays the cost.
pub(super) struct Spent {
    /// What the mana that remembers leaves of the cost.
    pub(super) rest: ManaCost<u64, u64>,
    /// The restricted mana of the plan's steps that it spends, but for the next.
    pub(super) restricted: [u32; KINDS],
    /// The mana of the plan's steps that can't pay generic mana that it spends.
    pub(super) colored: [u32; KINDS],
}

impl Spent {
    /// A plan that spends no mana that remembers on `cost`.
    #[inline]
    pub(super) fn none(cost: ManaCost<u64, u64>) -> Self {
        Spent {
            rest: cost,
            restricted: [0; KINDS],
            colored: [0; KINDS],
        }
    }

    /// What a plan spends of the mana that remembers: that `ch` chose and `steps` make, beside
    /// `pool`. `extra_restricted` is the restricted mana of the steps beyond those of `ch`. None
    /// where its mana that can't pay generic mana leaves some of `cost` unpaid.
    pub(super) fn of<L: Layout>(
        sources: &Sources<L>,
        ch: &Chosen<L>,
        pool: [L::Mana; KINDS],
        extra_restricted: &[u32; KINDS],
        steps: &[Step<L::Mana>],
        cost: ManaCost<u64, u64>,
    ) -> Result<Option<Self>, Full> {
        if let Some(colored) = sources.colored() {
            return spend(sources, colored, ch, pool, extra_restricted, steps, cost);
        }
        let (rest, restricted) = after_restricted_for(cost, sources, ch, extra_restricted, pool);
        Ok(Some(Spent {
            restricted,
            ..Spent::none(rest)
        }))
    }
}

/// How the mana that `ch` chose and `steps` make, with `pool`, pays `cost`, if it does.
/// `extra_restricted` is the restricted mana of the steps beyond those of `ch`.
#[cold]
#[inline(never)]
fn spend<L: Layout>(
    sources: &Sources<L>,
    colored: &Colored<L>,
    ch: &Chosen<L>,
    pool: [L::Mana; KINDS],
    extra_restricted: &[u32; KINDS],
    steps: &[Step<L::Mana>],
    cost: ManaCost<u64, u64>,
) -> Result<Option<Spent>, Full> {
    let mut others = *extra_restricted;
    let priced = steps.get(ch.steps.len()..).unwrap_or_default();
    for (others, colored) in others.iter_mut().zip(made_colored(sources, priced)) {
        *others -= u32::try_from(colored).map_err(|_| Full::here())?;
    }
    let mut found = None;
    each_covered(sources, colored, ch.rem_used, steps, cost, &mut |(
        rest,
        spent,
    )| {
        let (rest, restricted) = after_restricted_for(rest, sources, ch, &others, pool);
        found = exact_concrete_spend::<L::Mana>(pool, rest).map(|_| Spent {
            rest,
            restricted,
            colored: spent.map(vellum_kernel::UnsignedNumber::to_u32_saturating),
        });
        Ok(found.is_some())
    })?;
    Ok(found)
}
