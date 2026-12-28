//! The mana solver's path for what its classes of sources cannot say: mana abilities with a
//! price ([`crate::table::is_priced`]) and products of several terms or of a counted amount
//! ([`crate::card::Ability::product`]). It is entered only in a game whose cards have one
//! ([`Capability::PricedMana`], [`Capability::ManaChanges`]), and only where the plain path
//! found no payment ([`super::Funds::pays_for`]) or after it listed its plans
//! ([`super::plans_accepting`]), so a game without these cards runs none of it.
//!
//! A payment here is a sequence: mana abilities activated in order, each paying its own price
//! from the mana in the pool as it then stands, the floating mana and what earlier activations
//! made, and then the cost paid from the pool (see [CR 605.3a]): "A player may activate an
//! activated mana ability whenever they have priority, whenever they are casting a spell or
//! activating an ability that requires a mana payment, or whenever a rule or effect asks for a
//! mana payment".
//!
//! Implements: none. Plans and carries out sequences of priced or multi-term mana abilities.
//!
//! [CR 605.3a]: https://yawgatog.com/resources/magic-rules/#R6053a

mod additions;
mod assign;
mod carry;
mod colored;
mod converted;
mod extra;
mod graveyard;
mod manual;
mod marked;
mod objects;
mod outlets;
mod payability;
mod pays_dfs;
mod plans;
mod prune;
mod reach;
mod recount;
mod repeats;
mod terms;
mod unlimited;
mod walk;
mod waste;

use vellum_card::mana::{HybridCounts as _, SymbolCount};
use vellum_kernel::{Number, UnsignedNumber};

use std::collections::{BTreeMap, BTreeSet};

use crate::bitboard::Bitboard;
use crate::card::ManaCost;
use crate::fixed::Full;
use crate::layout::{Layout, Table};
use crate::state::State;
use crate::table::{Capability, GameTable};

use super::pool::{Funds, Outlets};
use super::remembered::Paying;
use super::solver::RememberedSet;
use super::sources::Sources;
use super::units::Units;
use super::{KINDS, Taps};

pub(super) use super::units::RichSupply;
pub(super) use carry::{activate_extra_step, pay};
pub(crate) use extra::Extra;
pub(super) use graveyard::collect_graveyard;
pub(super) use manual::{manual_can_spend_after, manual_extra_options, manual_pay_extra};
pub(super) use marked::{all_spent, spent as marked_spent, watched_extras};
pub(super) use objects::pays_with_objects;
pub(super) use outlets::pays_through_outlets;
pub(super) use outlets::removes_a_permanent;
pub(crate) use outlets::{Outlet, outlets, outlets_for};
use payability::each_pool_payment;
use pays_dfs::pays_dfs;
pub(super) use plans::{each_plan, plan_taps, plans};
pub(super) use reach::out_of_reach;
use recount::pays_as_counted;
pub(super) use recount::pays_with_sources;
pub(super) use terms::{EvaluatedTerm, RichActivation, collect_extra};
pub(super) use unlimited::{exchanges, order_exhausts, order_firsts};

/// One activation in a rich plan's sequence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Step<M> {
    pub(super) extra: u16,
    pub(super) activation: usize,
    pub(super) price_spend: [u32; KINDS],
    /// Unrestricted mana added to the pool by this activation.
    pub(super) made: [M; KINDS],
    /// Restricted mana added to `remembered_mana` by this activation (zero unless restricted).
    pub(super) restricted_made: [M; KINDS],
}

/// The sequence of activations a rich [`Plan`] performs.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct Sequence<M> {
    /// `(class_index, color_index)` for each plain source tapped before the sequence.
    pub(super) plain: Vec<(u8, u8)>,
    pub(super) steps: Vec<Step<M>>,
    /// Concrete unrestricted mana spent from the pool on the final cost.
    pub(super) final_spend: [M; KINDS],
    /// Concrete restricted mana from `steps` spent on the final cost.
    pub(super) restricted_spend: [u32; KINDS],
    /// The mana from `steps` that can't pay generic mana ([`super::colored`]) spent on the cost,
    /// apart from `restricted_spend`.
    pub(super) colored_spend: [u32; KINDS],
}

impl<M> Sequence<M> {
    #[cold]
    #[inline(never)]
    pub(super) fn sacrificed<L: Layout>(&self, extras: &[Extra<L>]) -> u16 {
        self.steps.iter().fold(0, |count, step| {
            let activation = &extras[usize::from(step.extra)].activations[step.activation];
            count + u16::from(activation.consumed)
        })
    }

    /// How many of its activations take life or energy, and the life they take together.
    #[cold]
    #[inline(never)]
    pub(super) fn life<L: Layout>(&self, extras: &[Extra<L>]) -> (u16, i64) {
        self.steps.iter().fold((0, 0), |(count, life), step| {
            let toll = extras[usize::from(step.extra)].activations[step.activation].toll;
            (
                count + u16::from(!toll.is_none()),
                life + i64::from(toll.life),
            )
        })
    }

    #[cold]
    #[inline(never)]
    pub(super) fn untaps<L: Layout>(&self, extras: &[Extra<L>]) -> bool {
        self.steps
            .iter()
            .any(|step| extras[usize::from(step.extra)].activations[step.activation].untaps)
    }
}

/// Whether any extra source has a restricted mana ability with a rider.
pub(super) fn has_rider<L: Layout>(extras: &[Extra<L>]) -> bool {
    extras.iter().any(|e| e.activations.iter().any(|a| a.rider))
}

/// Whether a plan's rich sequence activates a mana ability that can be activated only once, as
/// an exhaust ability (see CR 702.177a): a payment spends one only where no plan that keeps it
/// pays.
pub(super) fn spends_limited<L: Layout>(
    extras: &[Extra<L>],
    sequence: Option<&Sequence<L::Mana>>,
) -> bool {
    sequence.is_some_and(|seq| {
        seq.steps
            .iter()
            .any(|st| extras[usize::from(st.extra)].activations[st.activation].limited)
    })
}

/// Whether any extra source has a mana ability that exerts it.
pub(super) fn may_exert<L: Layout>(extras: &[Extra<L>]) -> bool {
    (extras.iter()).any(|e| e.activations.iter().any(|a| a.exerts))
}

/// How many permanents a plan's rich sequence exerts for mana, as "{R}, {T}, Exert this land: Add
/// {R}{R}." does.
pub(super) fn exerts<L: Layout>(
    extras: &[Extra<L>],
    sequence: Option<&Sequence<L::Mana>>,
) -> usize {
    sequence.map_or(0, |seq| {
        (seq.steps.iter())
            .filter(|st| extras[usize::from(st.extra)].activations[st.activation].exerts)
            .count()
    })
}

/// How much restricted mana from activations with a rider `plan`'s rich sequence spends.
pub(super) fn rides<L: Layout>(extras: &[Extra<L>], sequence: Option<&Sequence<L::Mana>>) -> u64 {
    let Some(seq) = sequence else {
        return 0;
    };
    let with_rider =
        |st: &&Step<L::Mana>| extras[usize::from(st.extra)].activations[st.activation].rider;
    (seq.restricted_spend.iter().enumerate())
        .map(|(kind, &spent)| {
            let made: u64 = (seq.steps.iter())
                .filter(with_rider)
                .map(|st| UnsignedNumber::to_u64(st.restricted_made[kind]))
                .sum();
            made.min(u64::from(spent))
        })
        .sum()
}

/// Whether the permanent in `slot` has any priced mana ability, multi-term/counted mana
/// ability, or live mana-changing effect that applies to it.
#[cold]
#[inline(never)]
pub(super) fn has_extra_mana<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    (s.has_mana_changes() && super::changes::matches_any(s, t, slot))
        || has_rich_ability(s, t, slot)
}

/// Whether the permanent in `slot` has a mana ability the plain classes cannot say: one
/// planned in sequence whatever the game, or one that a static ability gives a price.
pub(super) fn has_rich_ability<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    s.abilities(t, slot).any(|(ability, a)| {
        crate::table::is_planned(a) || super::limits::is_limited_loan(s, t, ability, a)
    }) || (t.can(Capability::ActivationTax) && super::limits::is_taxed(s, t, slot))
}

/// Whether `player`, whose funds the plain path found are `funds`, can pay `cost` with none of
/// `exclude` for what `paying` is for by activating priced mana abilities or abilities whose
/// product the classes cannot say, where the plain path found they cannot
/// ([`Funds::pays_for`]).
#[cold]
#[inline(never)]
pub(super) fn pays<L: Layout>(
    funds: &Funds<L>,
    s: &State<L>,
    t: &GameTable,
    cost: ManaCost<impl vellum_kernel::UnsignedNumber, impl SymbolCount>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
    outlets: Outlets,
) -> bool {
    !out_of_reach(funds, s, t, cost, exclude, paying) && {
        let Ok(sources) = Sources::of(s, t, funds.player(), exclude, paying) else {
            // More classes than Small holds: say it may be paid so the payment's own scan
            // widens.
            return super::approximate::assumed_payable();
        };
        pays_with_sources(s, t, funds.player(), cost, &sources)
            .unwrap_or_else(|_| super::approximate::assumed_payable())
    } || (outlets == Outlets::Count
            && t.can(Capability::PricedMana)
            // Too many classes for Small, as above.
            && pays_through_outlets(s, t, funds.player(), cost, exclude, paying)
                .unwrap_or_else(|_| super::approximate::assumed_payable()))
}

/// Whether `cost` is payable starting from `pool`, the untapped plain sources not in `taps`, the
/// remembered mana not in `rem_used`, and the extras not in `extra_used`.
pub(super) fn pays_from_state<L: Layout>(
    pool: [L::Mana; KINDS],
    sources: &Sources<L>,
    taps: &Taps<L>,
    rem_used: RememberedSet,
    extra_used: &Taps<L>,
    cost: ManaCost<impl vellum_kernel::UnsignedNumber, impl SymbolCount>,
) -> Result<bool, Full> {
    pays_from_state_with(
        pool,
        sources,
        taps,
        rem_used,
        extra_used,
        None,
        cost,
        &RichSupply::NONE,
    )
}

/// [`pays_from_state`] with an optional unplayed land `(kinds, amount)` the look-ahead
/// considers, and the units of `spare` beside, which pay the cost and never a price, as the
/// creatures or artifacts tapped for convoke or improvise do.
#[allow(clippy::too_many_arguments)]
pub(super) fn pays_from_state_with<L: Layout>(
    pool: [L::Mana; KINDS],
    sources: &Sources<L>,
    taps: &Taps<L>,
    rem_used: RememberedSet,
    extra_used: &Taps<L>,
    bonus_land: Option<(u8, u8)>,
    cost: ManaCost<impl vellum_kernel::UnsignedNumber, impl SymbolCount>,
    spare: &RichSupply,
) -> Result<bool, Full> {
    let mut base = RichSupply::NONE;
    for (k, &n) in pool.iter().enumerate() {
        base.add(1 << k, n.to_i64());
    }
    if let Some((kinds, amount)) = bonus_land {
        base.add(kinds, amount.into());
    }
    pays_from_units_with(base, sources, taps, rem_used, extra_used, cost, spare, None)
}

/// Whether `cost` is payable from the units of `base`, which may pay a price or the cost, those
/// of `spare`, which pay only the cost, and every source of `sources`.
pub(super) fn pays_from_units<L: Layout>(
    base: &RichSupply,
    sources: &Sources<L>,
    spare: &RichSupply,
    cost: ManaCost<impl vellum_kernel::UnsignedNumber, impl SymbolCount>,
) -> Result<bool, Full> {
    pays_from_units_with(
        *base,
        sources,
        &Table::filled(0),
        0,
        &Table::filled(0),
        cost,
        spare,
        None,
    )
}

/// The answers [`pays_from_state_memo`] has found for one list of costs, by the cost's place
/// in that list and the searched supply: the units that may pay a price and those that pay
/// only the cost (as [`searched_units`] keys them), the members of each [`Split`], and the
/// activations used of each extra. The answer depends on nothing else for one [`Sources`],
/// so two plans that leave the same supply share it. It is ordered, not hashed, because the
/// engine crates use no randomly seeded hashing.
pub(super) type PaysMemo = BTreeMap<(usize, Vec<(u8, i64)>, Vec<[u8; 6]>, Vec<u8>), bool>;

/// [`pays_from_state_with`] for the cost at place `id` of a list of costs that `memo` holds
/// the answers for, with the same `sources`. The look-ahead asks it of every cost the player
/// might still pay for every plan of a payment ([`super::lookahead::still_payable`]), and
/// with lands that each make several kinds of mana, many plans leave the same supply. An
/// unplayed `bonus_land` is part of the searched supply, so the key tells it apart.
#[allow(clippy::too_many_arguments)]
pub(super) fn pays_from_state_memo<L: Layout>(
    memo: &mut PaysMemo,
    id: usize,
    pool: [L::Mana; KINDS],
    sources: &Sources<L>,
    taps: &Taps<L>,
    rem_used: RememberedSet,
    extra_used: &Taps<L>,
    bonus_land: Option<(u8, u8)>,
    cost: ManaCost,
) -> Result<bool, Full> {
    let mut base = RichSupply::NONE;
    for (k, &n) in pool.iter().enumerate() {
        base.add(1 << k, n.to_i64());
    }
    if let Some((kinds, amount)) = bonus_land {
        base.add(kinds, amount.into());
    }
    pays_from_units_with(
        base,
        sources,
        taps,
        rem_used,
        extra_used,
        cost,
        &RichSupply::NONE,
        Some((memo, id)),
    )
}

/// [`pays_from_state_with`] with the pool and any unplayed land already counted in `base`,
/// remembering the answer of a search in `memo` when one is given.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub(super) fn pays_from_units_with<L: Layout>(
    mut base: RichSupply,
    sources: &Sources<L>,
    taps: &Taps<L>,
    rem_used: RememberedSet,
    extra_used: &Taps<L>,
    cost: ManaCost<impl vellum_kernel::UnsignedNumber, impl SymbolCount>,
    spare: &RichSupply,
    memo: Option<(&mut PaysMemo, usize)>,
) -> Result<bool, Full> {
    if cost.has_other_ways() {
        return super::monocolored::any(cost, &mut |cost| {
            pays_from_units_with(base, sources, taps, rem_used, extra_used, cost, spare, None)
        });
    }
    if let Some(colored) = sources.colored() {
        let (used, spent) = (extra_used, rem_used);
        return super::colored::pays(&base, colored, sources, taps, spent, used, cost, spare);
    }
    let mut restricted = *spare;
    for (i, &(_, kind, _)) in sources.remembered().iter().enumerate() {
        if rem_used & (1 << i) == 0 {
            restricted.add(1 << kind, 1_u8.into());
        }
    }
    let mut splits = Vec::new();
    let classes = sources.classes();
    for (i, c) in classes.iter().enumerate() {
        if c.is_twin() {
            continue;
        }
        // Remaining untapped sources in this class; saturating at 0 means none left.
        let avail = c
            .count()
            .saturating_sub(taps[i])
            .saturating_sub(c.twin().map_or(0, |tw| taps[usize::from(tw)]));
        if avail == 0 {
            continue;
        }
        if c.is_restricted() {
            restricted.add(c.kinds, (u16::from(c.amount) * u16::from(avail)).into());
        } else if let Some(tw) = c.twin() {
            let other = &classes[usize::from(tw)];
            if other.is_restricted() {
                // A permanent with both unrestricted and restricted mana abilities, as Cavern
                // of Souls: tapped for the first, its mana may pay a price; tapped for the
                // second, only the cost, which either's mana pays (see CR 106.6).
                let (kinds, amount) =
                    super::sources::capacity(c.kinds, c.amount, Some((other.kinds, other.amount)));
                splits.push(Split {
                    plain: (c.kinds, c.amount),
                    either: (kinds, amount),
                    avail,
                    either_pays_price: false,
                });
            } else if other.is_alternative() || (other.kinds != c.kinds && other.amount != c.amount)
            {
                // A source whose mutually exclusive mana abilities make two amounts of different
                // kinds (as Ancient Tomb under Yavimaya, Cradle of Growth, or a creature with
                // `{T}, Sacrifice: Add {W}{W}` under Cryptolith Rite): tapped for either, its
                // mana may pay a price.
                splits.push(Split {
                    plain: (c.kinds, c.amount),
                    either: (other.kinds, other.amount),
                    avail,
                    either_pays_price: true,
                });
            } else {
                let (kinds, amount) =
                    super::sources::capacity(c.kinds, c.amount, Some((other.kinds, other.amount)));
                base.add(kinds, (u16::from(amount) * u16::from(avail)).into());
            }
        } else {
            base.add(c.kinds, (u16::from(c.amount) * u16::from(avail)).into());
        }
    }
    let capped = unlimited::cap(&sources.extras, extra_used, cost);
    let extra_used = capped.as_ref().unwrap_or(extra_used);
    if beyond_reach(
        &base,
        &restricted,
        &splits,
        &sources.extras,
        extra_used,
        cost,
    ) {
        return Ok(false);
    }
    if splits.is_empty()
        && let Some(pays) = payability::pays_with_free_sources(
            &base,
            &restricted,
            &sources.extras,
            extra_used,
            cost,
        )
    {
        return Ok(pays);
    }
    let Some((memo, id)) = memo else {
        return search_pays(&base, &restricted, &splits, sources, extra_used, cost);
    };
    let key = (
        id,
        searched_units(&base, &restricted),
        splits
            .iter()
            .map(|s| {
                let price = u8::from(s.either_pays_price);
                [s.plain.0, s.plain.1, s.either.0, s.either.1, s.avail, price]
            })
            .collect(),
        extra_used.as_slice().to_vec(),
    );
    if let Some(&pays) = memo.get(&key) {
        return Ok(pays);
    }
    let pays = search_pays(&base, &restricted, &splits, sources, extra_used, cost)?;
    memo.insert(key, pays);
    Ok(pays)
}

/// Whether some order of the activations of `sources`' extras not in `extra_used` pays `cost`
/// from `base`, `restricted` and the members of `splits`.
fn search_pays<L: Layout>(
    base: &RichSupply,
    restricted: &RichSupply,
    splits: &[Split],
    sources: &Sources<L>,
    extra_used: &Taps<L>,
    cost: ManaCost<impl vellum_kernel::UnsignedNumber, impl SymbolCount>,
) -> Result<bool, Full> {
    // A permanent whose mana abilities all lack a price is tapped up front: more mana never
    // makes a cost unpayable, and what it makes may pay a price (except the restricted part of
    // a restricted ability, which pays only the cost). Only the order of priced activations
    // matters, so the search below tries orders of those alone. Each starting state is one way
    // of choosing what those permanents make, kept once.
    let mut used = extra_used.clone();
    let budget = unlimited::Budget::of(sources);
    let mut starts = BTreeSet::from([(*base, *restricted)]);
    for (i, extra) in sources.extras.iter().enumerate() {
        // Remaining unused activations in this extra class; saturating at 0 means none left.
        let left = extra.count.saturating_sub(used[i]);
        if left == 0 || !extra.is_free() {
            continue;
        }
        let mut outcomes = BTreeSet::new();
        for act in extra.activations.iter().filter(|act| !act.fewer) {
            act.each_units_split(&RichSupply::NONE, &RichSupply::NONE, &mut |u, r| {
                outcomes.insert((u, r));
                Ok(true)
            })?;
        }
        let kept = if outcomes.len() > 1 {
            collapse_single_outcomes(outcomes)
        } else {
            outcomes
        };
        if kept.len() == 1 {
            let (mu, mr) = kept.into_iter().next().expect("one outcome");
            let mul = i64::from(left);
            let scale = |s: &RichSupply| {
                s.nonempty().fold(RichSupply::NONE, |mut out, (k, n)| {
                    out.add(k, n.saturating_mul(mul));
                    out
                })
            };
            let (au, ar) = if left == 1 {
                (mu, mr)
            } else {
                (scale(&mu), scale(&mr))
            };
            starts = starts
                .into_iter()
                .map(|(su, sr)| (add_units(&su, &au), add_units(&sr, &ar)))
                .collect();
        } else {
            let mut all_free_used = used.clone();
            for (j, e) in sources.extras.iter().enumerate() {
                if e.is_free() {
                    all_free_used[j] = e.count;
                }
            }
            for _ in 0..left {
                starts = starts
                    .iter()
                    .flat_map(|(su, sr)| {
                        kept.iter()
                            .map(move |(mu, mr)| (add_units(su, mu), add_units(sr, mr)))
                    })
                    .collect();
                for (su, sr) in &starts {
                    if split_pays(
                        su,
                        sr,
                        splits,
                        all_free_used.clone(),
                        &sources.extras,
                        budget,
                        cost,
                    )? {
                        return Ok(true);
                    }
                }
            }
        }
        used[i] = extra.count;
    }
    for (start_u, start_r) in starts {
        if split_pays(
            &start_u,
            &start_r,
            splits,
            used.clone(),
            &sources.extras,
            budget,
            cost,
        )? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Collapses single-unit outcomes by bitwise-ORing their kinds so a mana ability that adds one
/// mana of any color stays one outcome instead of multiplying `starts`.
#[cold]
fn collapse_single_outcomes(
    outcomes: BTreeSet<(RichSupply, RichSupply)>,
) -> BTreeSet<(RichSupply, RichSupply)> {
    let (mut unres_k, mut res_k, mut kept) = (0u8, 0u8, BTreeSet::new());
    let one_kind = |s: &RichSupply| match (s.nonempty().next(), s.nonempty().nth(1)) {
        (Some((k, 1)), None) => Some(k),
        _ => None,
    };
    for (u, r) in outcomes {
        if r == RichSupply::NONE
            && let Some(k) = one_kind(&u)
        {
            unres_k |= k;
        } else if u == RichSupply::NONE
            && let Some(k) = one_kind(&r)
        {
            res_k |= k;
        } else {
            kept.insert((u, r));
        }
    }
    if unres_k != 0 {
        let mut u = RichSupply::NONE;
        u.add(unres_k, 1);
        kept.insert((u, RichSupply::NONE));
    }
    if res_k != 0 && (res_k & unres_k) != res_k {
        let mut r = RichSupply::NONE;
        r.add(res_k, 1);
        kept.insert((RichSupply::NONE, r));
    }
    kept
}

/// Whether `cost` needs more mana, or more of one kind for its colored and colorless symbols,
/// than the units of `base` and `restricted`, the members of `splits` and the unused
/// activations of `extras` could make together, each extra at its most and paying no price:
/// then no order of activations pays it, and the search for one is skipped. The look-ahead
/// asks this of each cost a player may still pay ([`super::lookahead`]), and with a priced
/// mana ability on the battlefield, such as Talon Gates of Madara's, most of those it asks
/// about are out of reach. A Phyrexian symbol, which life may pay, is never out of reach.
fn beyond_reach<L: Layout>(
    base: &RichSupply,
    restricted: &RichSupply,
    splits: &[Split],
    extras: &[Extra<L>],
    extra_used: &Taps<L>,
    cost: ManaCost<impl vellum_kernel::UnsignedNumber, impl SymbolCount>,
) -> bool {
    if cost.hybrid.phyrexian() > 0 {
        return false;
    }
    let mut exchanged = 0u8;
    let mut total = 0u64;
    let mut by_kind = [0u64; KINDS];
    let mut add = |kinds: u8, n: u64| {
        total = total.saturating_add(n);
        for (k, most) in by_kind.iter_mut().enumerate() {
            if kinds & (1 << k) != 0 {
                *most = most.saturating_add(n);
            }
        }
    };
    for (kinds, n) in base.nonempty().chain(restricted.nonempty()) {
        add(kinds, n.to_i64().unsigned_abs());
    }
    for split in splits {
        let amount = split.plain.1.max(split.either.1);
        add(
            split.plain.0 | split.either.0,
            u64::from(amount) * u64::from(split.avail),
        );
    }
    for (extra, &used) in extras.iter().zip(extra_used.as_slice()) {
        // Unused activations of this extra; saturating at 0 means none left.
        let left = extra.count.saturating_sub(used);
        let kinds = extra.activations.iter().fold(0u8, |kinds, act| {
            act.terms()
                .iter()
                .fold(kinds, |kinds, term| kinds | term.kinds)
        });
        // What an unlimited ability exchanges its price for adds no mana, only kinds.
        if left > 0 && unlimited::exchanges(extra) {
            exchanged |= kinds;
            continue;
        }
        add(kinds, u64::from(left).saturating_mul(extra.most));
    }
    total < cost.total(0)
        || (0..KINDS)
            .any(|k| exchanged & (1 << k) == 0 && by_kind[k] < Into::<u64>::into(cost.symbols[k]))
}

/// The members of a class with a restricted twin class ([`super::sources::Class::twin`]): how
/// many are untapped, and the kinds and amount of mana one makes tapped for its unrestricted
/// mana, which may pay a price, and for either, which pays only the cost. Likewise the members
/// of the class of a source's smaller amount whose twin is the class of its larger amount
/// (`Class::is_alternative`), with `either` the larger amount, whose mana may pay a price too.
struct Split {
    plain: (u8, u8),
    either: (u8, u8),
    avail: u8,
    /// Whether the mana of `either` may pay a price, as that of a source's larger amount may.
    either_pays_price: bool,
}

/// [`pays_dfs`] for each way of dividing the members of each of `splits` between mana that may
/// pay a price, added to `base`, and mana that pays the cost, added to `restricted` unless it
/// may pay a price too ([`Split::either_pays_price`]).
#[allow(clippy::too_many_arguments)]
fn split_pays<L: Layout>(
    base: &RichSupply,
    restricted: &RichSupply,
    splits: &[Split],
    used: Taps<L>,
    extras: &[Extra<L>],
    budget: unlimited::Budget,
    cost: ManaCost<impl vellum_kernel::UnsignedNumber, impl SymbolCount>,
) -> Result<bool, Full> {
    let Some((split, rest)) = splits.split_first() else {
        let mut seen = Searched::new();
        return pays_dfs(base, restricted, used, extras, budget, cost, &mut seen);
    };
    for n in 0..=split.avail {
        let mut base = *base;
        let mut restricted = *restricted;
        base.add(
            split.plain.0,
            (u16::from(split.plain.1) * u16::from(n)).into(),
        );
        let either = if split.either_pays_price {
            &mut base
        } else {
            &mut restricted
        };
        either.add(
            split.either.0,
            (u16::from(split.either.1) * u16::from(split.avail - n)).into(),
        );
        if split_pays(&base, &restricted, rest, used.clone(), extras, budget, cost)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The positions [`pays_dfs`] has searched: the activations used of each extra and the
/// budget left for more, with the pool and restricted mana as [`searched_units`] keys them. It is ordered, not hashed, because the
/// engine crates use no randomly seeded hashing.
type Searched = BTreeSet<(Vec<u8>, unlimited::Budget, Vec<(u8, i64)>)>;

/// The key [`pays_dfs`] remembers a searched pool and restricted mana by: the nonempty sets of
/// kinds of each with their counts, in order, the two lists apart by a set of kinds no unit
/// has. Two keys are equal exactly when both supplies are, and a key holds a few entries
/// where the supplies' tables hold 64 counts each, which a set of whole tables would copy
/// and shift on every insert.
fn searched_units(pool: &RichSupply, restricted: &RichSupply) -> Vec<(u8, i64)> {
    const APART: (u8, i64) = (u8::MAX, 0);
    pool.nonempty()
        .chain(std::iter::once(APART))
        .chain(restricted.nonempty())
        .collect()
}

fn add_units(a: &RichSupply, b: &RichSupply) -> RichSupply {
    let mut sum = *a;
    for (kinds, n) in b.nonempty() {
        sum.add(kinds, n);
    }
    sum
}

fn each_units_payment<N: Number>(
    pool: &Units<N>,
    price: ManaCost,
    f: &mut dyn FnMut(Units<N>) -> Result<bool, Full>,
) -> Result<bool, Full> {
    each_payment(pool, price, false, f)
}

/// [`each_units_payment`] for a search that asks only whether some payment leads on to paying
/// the cost, as [`pays_dfs`] does. Of the ways to pay a price with only generic mana, it calls
/// `f` only with those that spend no unit while a unit of fewer kinds is left: spending the
/// unit of fewer kinds instead leaves a pool that pays whatever the other pool pays, since a
/// unit of more kinds can pay any symbol one of fewer kinds can. With Yavimaya, Cradle of
/// Growth making every land a Forest, the lands' units are of several sets of kinds, and the
/// price of a priced mana ability such as Talon Gates of Madara's {1} could otherwise be paid
/// from each of them in turn.
fn each_least_units_payment<N: Number>(
    pool: &Units<N>,
    price: ManaCost,
    f: &mut dyn FnMut(Units<N>) -> Result<bool, Full>,
) -> Result<bool, Full> {
    each_payment(pool, price, prune::generic_only(price), f)
}

fn each_payment<N: Number>(
    pool: &Units<N>,
    price: ManaCost,
    least: bool,
    f: &mut dyn FnMut(Units<N>) -> Result<bool, Full>,
) -> Result<bool, Full> {
    let total = u32::try_from(price.total(0)).expect("printed price fits in u32");
    if total == 0 {
        return f(*pool);
    }
    let buckets: Vec<(u8, N)> = pool.nonempty().collect();
    let mut counts = vec![N::ZERO; buckets.len()];
    let payment = Payment {
        buckets: &buckets,
        price,
        pool,
        least,
    };
    choose_units_payment(&payment, 0, total, &mut counts, f)
}

/// What [`choose_units_payment`] chooses from: the units of `pool` by set of kinds, in
/// increasing order of the sets, so that every subset of a set comes before it. `least`: spend
/// no unit of a set while a unit of a subset of it is left ([`each_least_units_payment`]).
struct Payment<'a, N: Number> {
    buckets: &'a [(u8, N)],
    price: ManaCost,
    pool: &'a Units<N>,
    least: bool,
}

fn choose_units_payment<N: Number>(
    payment: &Payment<'_, N>,
    at: usize,
    left: u32,
    counts: &mut [N],
    f: &mut dyn FnMut(Units<N>) -> Result<bool, Full>,
) -> Result<bool, Full> {
    let buckets = payment.buckets;
    if left == 0 {
        let mut spent = Units::<N>::NONE;
        for (&(kinds, _), &n) in buckets.iter().zip(counts.iter()) {
            if !n.is_zero() {
                spent.add(kinds, n);
            }
        }
        if !spent.pays(payment.price) {
            return Ok(true);
        }
        let mut rem = *payment.pool;
        for (&(kinds, _), &n) in buckets.iter().zip(counts.iter()) {
            if !n.is_zero() {
                rem.take(kinds, n);
            }
        }
        return f(rem);
    }
    if at == buckets.len() {
        return Ok(true);
    }
    let (kinds, avail) = buckets[at];
    let subset_left = payment.least
        && buckets[..at]
            .iter()
            .zip(counts.iter())
            .any(|(&(sub, n), &spent)| sub & kinds == sub && spent < n);
    let avail = if subset_left {
        0
    } else {
        avail.to_i64().unsigned_abs()
    };
    let max_take = u32::try_from(avail.min(left.into())).expect("bounded by the cost");
    // A search for any payment that leads on tries the units of fewest kinds first, which most
    // often leave the pool that pays: the order decides only how soon it finds one.
    let order = |n: u32| if payment.least { max_take - n } else { n };
    for n in (0..=max_take).map(order) {
        counts[at] = N::try_from_i64(n.into()).expect("bounded by the mana bucket");
        if !choose_units_payment(payment, at + 1, left - n, counts, f)? {
            counts[at] = N::ZERO;
            return Ok(false);
        }
    }
    counts[at] = N::ZERO;
    Ok(true)
}
