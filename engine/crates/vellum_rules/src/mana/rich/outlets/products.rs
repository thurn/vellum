//! What activating an outlet adds to a payment ([`OutletMana`]), after any effect that changes the
//! mana of its {T}.
//!
//! Implements: none. Counts the mana that one activation of an outlet adds.

use std::borrow::Cow;

use crate::bitboard::Bitboard;
use crate::card::ManaSet;
use crate::fixed::Full;
use crate::ids::SlotId;
use crate::layout::Layout;
use crate::state::State;
use crate::table::{GameTable, OutletMana, outlet_mana};
use vellum_kernel::state::AddedAs;

use super::super::super::KINDS;
use super::super::super::changes::{self, Product};
use super::super::super::outlet::fixed_terms;
use super::super::super::remembered::Paying;
use super::{Outlet, RichSupply, Search};

/// Whether the mana of outlet `o` may be spent on what `paying` is for: always, unless a
/// restriction says what it may be spent on.
pub(super) fn may_pay<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    o: &Outlet<L>,
    paying: Paying<L>,
) -> bool {
    o.printed.spend().is_none() || paying.accepts_from(s, t, o.slot, (o.ability, o.printed))
}

/// What an outlet adds by the value of what it takes ([`Outlet::value`]): one product, but for an
/// outlet that adds as much mana as a mana value.
pub(super) struct Products<S: SlotId> {
    by_value: Vec<(u64, OutletProduct)>,
    /// The permanents on the battlefield whose triggered mana-adding ability matches this outlet,
    /// other than the outlet itself when its cost sacrifices it. Removing one drops its addition
    /// (see [CR 106.12a]).
    ///
    /// [CR 106.12a]: https://yawgatog.com/resources/magic-rules/#R10612a
    pub(super) addition_sources: Bitboard<S>,
}

impl<S: SlotId> Products<S> {
    pub(super) fn of<L: Layout<Slot = S>>(
        s: &State<L>,
        t: &GameTable,
        o: &Outlet<L>,
        has_changes: bool,
    ) -> Result<Self, Full> {
        let initial_removed = if o.sacrifices_self {
            Bitboard::single(o.slot)
        } else {
            Bitboard::EMPTY
        };
        let addition_sources = if has_changes && is_changed(s, t, o) {
            changes::addition_sources(s, t, (s.controller(o.slot), o.slot), o.taps_self)
                & !initial_removed
        } else {
            Bitboard::EMPTY
        };
        let by_value = match outlet_mana(o.printed).expect("an outlet's mana") {
            OutletMana::ManaValue { .. } => {
                let mut values: Vec<u64> =
                    (o.fodder.one_per_stack().sorted(|slot| slot).into_iter())
                        .map(|slot| s.mana_value(t, slot))
                        .collect();
                values.sort_unstable();
                values.dedup();
                values
                    .into_iter()
                    .map(|value| {
                        Ok((
                            value,
                            product_for(s, t, o, value, has_changes, initial_removed)?,
                        ))
                    })
                    .collect::<Result<_, Full>>()?
            }
            OutletMana::OneKind { .. }
            | OutletMana::Each { .. }
            | OutletMana::Terms(_)
            | OutletMana::PaidCouldProduce { .. } => {
                vec![(0, product_for(s, t, o, 0, has_changes, initial_removed)?)]
            }
        };
        Ok(Self {
            by_value,
            addition_sources,
        })
    }

    /// What the outlet adds as it takes an object of this value.
    pub(super) fn at(&self, value: u64) -> &OutletProduct {
        let found = self.by_value.iter().find(|(n, _)| *n == value);
        &found.expect("a product for each object an outlet takes").1
    }

    /// What it adds as it takes an object of the greatest value.
    pub(super) fn most(&self) -> &OutletProduct {
        &self
            .by_value
            .last()
            .expect("an outlet offered takes an object")
            .1
    }

    /// Outcomes for taking an object of `value` once the permanents in `gone` have left the
    /// battlefield.
    pub(super) fn outcomes_for<L: Layout<Slot = S>>(
        &self,
        s: &State<L>,
        t: &GameTable,
        o: &Outlet<L>,
        value: u64,
        gone: Bitboard<S>,
    ) -> Result<Cow<'_, [RichSupply]>, Full> {
        let removed = gone & self.addition_sources;
        if removed.is_empty() {
            return Ok(Cow::Borrowed(&self.at(value).outcomes));
        }
        let removed = if o.sacrifices_self {
            removed | Bitboard::single(o.slot)
        } else {
            removed
        };
        Ok(Cow::Owned(
            product_for(s, t, o, value, true, removed)?.outcomes,
        ))
    }

    /// [`Products::outcomes_for`] for the greatest value ([`Products::most`]).
    pub(super) fn outcomes_most<L: Layout<Slot = S>>(
        &self,
        s: &State<L>,
        t: &GameTable,
        o: &Outlet<L>,
        gone: Bitboard<S>,
    ) -> Result<Cow<'_, [RichSupply]>, Full> {
        let value = self
            .by_value
            .last()
            .expect("an outlet offered takes an object")
            .0;
        self.outcomes_for(s, t, o, value, gone)
    }
}

fn product_for<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    o: &Outlet<L>,
    value: u64,
    has_changes: bool,
    removed: Bitboard<L::Slot>,
) -> Result<OutletProduct, Full> {
    let of_units = |units: &[(u8, u64)]| of_units(s, t, o, units, has_changes, removed);
    match outlet_mana(o.printed).expect("an outlet's mana") {
        OutletMana::OneKind { kinds, amount } => {
            let base = ManaSet {
                colors: kinds,
                amount,
            };
            of_one_kind(s, t, o, base, has_changes, removed)
        }
        OutletMana::Each { colors, amount } => of_units(&vec![(colors, 1); usize::from(amount)]),
        OutletMana::Terms(terms) => {
            let units: Vec<_> = (fixed_terms(terms))
                .map(|(color, n)| (1 << color.index(), n))
                .collect();
            of_units(&units)
        }
        // No payment activates one (`super::outlets`).
        OutletMana::PaidCouldProduce { .. } => of_units(&[]),
        OutletMana::ManaValue { kinds, more } => {
            let n = value.saturating_add(more.into());
            if kinds.is_power_of_two() || n == 0 {
                of_units(&[(kinds, n)])
            } else {
                // All of it is one kind. No cost needs more of it than a byte holds.
                let base = ManaSet {
                    colors: kinds,
                    amount: u8::try_from(n).unwrap_or(u8::MAX),
                };
                of_one_kind(s, t, o, base, has_changes, removed)
            }
        }
    }
}

/// What one outlet adds when activated, after any live mana-changing effects on its tap.
pub(super) struct OutletProduct {
    /// Union of kinds the outlet's own (or replacement) mana may add, for [`Search::most`].
    pub(super) most_kinds: u8,
    /// Maximum amount of that mana (including triggered type-produced additions), for
    /// [`Search::most`].
    pub(super) most_amount: u64,
    /// Fixed triggered additions, for [`Search::most`].
    pub(super) fixed: [u64; KINDS],
    /// Any-color triggered additions (`Added::AnyColor`), for [`Search::most`].
    pub(super) any_color: u64,
    /// Each distinct supply delta activating the outlet can add to the pool.
    pub(super) outcomes: Vec<RichSupply>,
}

/// Computes what outlet `o`, whose mana is all one kind, can add when activated, applying live
/// mana-changing effects (see [CR 106.12]) when `o`'s cost includes {T}.
///
/// [CR 106.12]: https://yawgatog.com/resources/magic-rules/#R10612
fn of_one_kind<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    o: &Outlet<L>,
    base: ManaSet,
    has_changes: bool,
    removed: Bitboard<L::Slot>,
) -> Result<OutletProduct, Full> {
    if !has_changes || !is_changed(s, t, o) {
        return Ok(OutletProduct {
            most_kinds: base.colors,
            most_amount: u64::from(base.amount),
            fixed: [0; KINDS],
            any_color: 0,
            outcomes: Search::<L>::add_mana(base, &RichSupply::NONE),
        });
    }
    let changes =
        changes::of_cost_without(s, t, (s.controller(o.slot), o.slot), o.taps_self, removed)?;
    let products = if changes.can_replace() {
        changes.products((u64::from(base.amount), base.colors))
    } else {
        vec![Product {
            mana: None,
            multiplier: changes.multiplier,
            recolored: 0,
        }]
    };
    let mut base_delta = RichSupply::NONE;
    for (k, &n) in changes.fixed.iter().enumerate() {
        if n > 0 {
            base_delta.add(1 << k, i64::try_from(n).map_err(|_| Full::here())?);
        }
    }
    if changes.any_color > 0 {
        base_delta.add(
            changes::ANY_COLOR_KINDS,
            i64::try_from(changes.any_color).map_err(|_| Full::here())?,
        );
    }
    let mut fixed = changes.fixed;
    let mut most_kinds = 0;
    let mut most_amount = 0u64;
    let mut outcomes = Vec::new();
    for product in products {
        let (colors, amount) = match product.mana {
            Some(mana) => (
                mana.colors,
                mana.amount
                    .checked_mul(product.multiplier)
                    .ok_or(Full::here())?,
            ),
            None => (
                product.own_kinds(base.colors),
                u64::from(base.amount)
                    .checked_mul(product.multiplier)
                    .ok_or(Full::here())?,
            ),
        };
        if colors == 0 || amount == 0 {
            continue;
        }
        let total = amount
            .checked_add(changes.type_produced)
            .ok_or(Full::here())?;
        let total_i64 = i64::try_from(total).map_err(|_| Full::here())?;
        let mut base_delta = base_delta;
        let as_color = add_as_color(&changes.added_as, colors, &mut base_delta)?;
        most_kinds |= colors | as_color.kinds;
        most_amount = most_amount.max(total.saturating_add(as_color.of_types));
        for (fixed, n) in fixed.iter_mut().zip(as_color.once) {
            *fixed = fixed.saturating_add(n);
        }
        // The kinds this product may make that a change adds one more of.
        let mut asked = false;
        for (k, &n) in changes.if_produced.iter().enumerate() {
            if n > 0 && colors & (1 << k) != 0 {
                asked = true;
                fixed[k] = fixed[k].max(changes.fixed[k].saturating_add(n));
            }
        }
        if !asked && (colors.is_power_of_two() || total == 1) {
            let mut d = base_delta;
            d.add(colors, total_i64);
            if !outcomes.contains(&d) {
                outcomes.push(d);
            }
        } else {
            for (k, &more) in changes.if_produced.iter().enumerate().take(KINDS) {
                let bit = 1u8 << k;
                if colors & bit != 0 {
                    let mut d = base_delta;
                    let more = i64::try_from(more).map_err(|_| Full::here())?;
                    d.add(bit, total_i64.checked_add(more).ok_or(Full::here())?);
                    if !outcomes.contains(&d) {
                        outcomes.push(d);
                    }
                }
            }
        }
    }
    Ok(OutletProduct {
        most_kinds,
        most_amount,
        fixed,
        any_color: changes.any_color,
        outcomes,
    })
}

/// Whether an effect may change the mana of the outlet `o`: one without {T} in its cost is changed only
/// by an effect about all that its controller's abilities add ([`vellum_card::ManaChange::ColoredBecomes`]).
fn is_changed<L: Layout>(s: &State<L>, t: &GameTable, o: &Outlet<L>) -> bool {
    o.taps_self || changes::colored_becomes(s, t, s.controller(o.slot)).is_some()
}

/// Computes what outlet `o` can add when activated, as [`of_one_kind`] does, for one that adds the
/// mana of `units`: some mana for each, of any of its kinds chosen apart. An effect that multiplies
/// the mana multiplies each unit, so the kinds are tried apart where there is one.
fn of_units<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    o: &Outlet<L>,
    units: &[(u8, u64)],
    has_changes: bool,
    removed: Bitboard<L::Slot>,
) -> Result<OutletProduct, Full> {
    let signed = |n: u64| i64::try_from(n).map_err(|_| Full::here());
    let total = units
        .iter()
        .fold(0u64, |all, &(_, n)| all.saturating_add(n));
    let most_kinds = units.iter().fold(0, |all, &(kinds, _)| all | kinds);
    if total == 0 {
        // Its activation takes something and adds nothing, so no payment needs it.
        return Ok(OutletProduct {
            most_kinds,
            most_amount: 0,
            fixed: [0; KINDS],
            any_color: 0,
            outcomes: Vec::new(),
        });
    }
    if !has_changes || !is_changed(s, t, o) {
        let mut all = RichSupply::NONE;
        for &(kinds, n) in units {
            all.add(kinds, signed(n)?);
        }
        return Ok(OutletProduct {
            most_kinds,
            most_amount: total,
            fixed: [0; KINDS],
            any_color: 0,
            outcomes: vec![all],
        });
    }
    let changes =
        changes::of_cost_without(s, t, (s.controller(o.slot), o.slot), o.taps_self, removed)?;
    let products = if changes.can_replace() {
        changes.products((total, most_kinds))
    } else {
        vec![Product {
            mana: None,
            multiplier: changes.multiplier,
            recolored: 0,
        }]
    };
    let mut base = RichSupply::NONE;
    for (k, &n) in changes.fixed.iter().enumerate() {
        if n > 0 {
            base.add(1 << k, signed(n)?);
        }
    }
    if changes.any_color > 0 {
        base.add(changes::ANY_COLOR_KINDS, signed(changes.any_color)?);
    }
    let mut found = OutletProduct {
        most_kinds,
        most_amount: 0,
        fixed: std::array::from_fn(|k| changes.fixed[k].saturating_add(changes.if_produced[k])),
        any_color: changes.any_color,
        outcomes: Vec::new(),
    };
    for product in products {
        // Each way to choose a kind for every unit, with how much of it is made.
        let ways: Vec<Vec<(usize, u64)>> = if let Some(mana) = product.mana {
            let amount = mana.amount.saturating_mul(product.multiplier);
            each_kind(mana.colors).map(|k| vec![(k, amount)]).collect()
        } else {
            units.iter().fold(vec![Vec::new()], |ways, &(kinds, n)| {
                let n = n.saturating_mul(product.multiplier);
                (ways.iter())
                    .flat_map(|way| {
                        each_kind(product.own_kinds(kinds))
                            .map(move |k| way.iter().copied().chain([(k, n)]).collect())
                    })
                    .collect()
            })
        };
        for way in ways {
            let mut delta = base;
            let kinds = way.iter().fold(0u8, |all, &(k, _)| all | (1 << k));
            let made = way.iter().fold(0u64, |all, &(_, n)| all.saturating_add(n));
            if made == 0 {
                continue;
            }
            found.most_kinds |= kinds;
            for (k, n) in way {
                delta.add(1 << k, signed(n)?);
            }
            for k in each_kind(kinds) {
                if changes.if_produced[k] > 0 {
                    delta.add(1 << k, signed(changes.if_produced[k])?);
                }
            }
            if changes.type_produced > 0 {
                delta.add(kinds, signed(changes.type_produced)?);
            }
            let as_color = add_as_color(&changes.added_as, kinds, &mut delta)?;
            found.most_kinds |= as_color.kinds;
            let made = made
                .saturating_add(changes.type_produced)
                .saturating_add(as_color.of_types);
            found.most_amount = found.most_amount.max(made);
            if !found.outcomes.contains(&delta) {
                found.outcomes.push(delta);
            }
        }
    }
    Ok(found)
}

/// The places of the kinds in `kinds`, a bit for each.
fn each_kind(kinds: u8) -> impl Iterator<Item = usize> {
    (0..KINDS).filter(move |k| kinds & (1 << k) != 0)
}

/// What [`add_as_color`] added.
struct AsColor {
    /// The kinds it may be.
    kinds: u8,
    /// How much is added for each mana of a type made.
    of_types: u64,
    /// By kind, how much is added once for a type made.
    once: [u64; KINDS],
}

/// Adds to `delta` what triggered mana abilities add as another color than the type made, for a
/// product that may make the kinds `made`.
fn add_as_color(
    added_as: &AddedAs<u64>,
    made: u8,
    delta: &mut RichSupply,
) -> Result<AsColor, Full> {
    let mut added = AsColor {
        kinds: 0,
        of_types: 0,
        once: [0; KINDS],
    };
    let Some(to) = added_as.color else {
        return Ok(added);
    };
    let number = |n| i64::try_from(n).map_err(|_| Full::here());
    for (k, &n) in added_as.if_produced.iter().enumerate() {
        if n > 0 && made & (1 << k) != 0 {
            delta.add(1 << to.index(), number(n)?);
            added.once[to.index()] = added.once[to.index()].saturating_add(n);
            added.kinds |= 1 << to.index();
        }
    }
    if added_as.type_produced > 0 {
        let kinds = changes::kinds_as(added_as.color, made);
        delta.add(kinds, number(added_as.type_produced)?);
        added.kinds |= kinds;
        added.of_types = added_as.type_produced;
    }
    Ok(added)
}
