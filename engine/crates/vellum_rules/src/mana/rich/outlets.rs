//! What outlets could add to a payment: mana abilities whose cost sacrifices or taps a
//! permanent their controller chooses ([`outlet_part`]), as "Sacrifice an artifact: Add
//! {C}{C}". The solver does not plan them, since which permanent is given up is a choice with
//! its own consequences, but whether a cost can be paid must count them, so that a spell
//! payable only by sacrificing to an outlet is offered.
//!
//! The search here tries every order of outlet activations over the permanents they could
//! take, each paying its own cost (see [CR 605.3a]): "A player may activate an activated mana
//! ability ... whenever they are casting a spell or activating an ability that requires a mana
//! payment". After each, the rest is checked as [`super::pays_from_units`] checks it, with
//! the permanents used so far left out. A permanent is taken at most once. A permanent may be
//! tapped for its own mana before it is sacrificed, since a tapped permanent can still be
//! sacrificed. A permanent an outlet taps may still sacrifice itself for its own mana where
//! that ability's cost has no {T}, as an Eldrazi Spawn's does. An outlet may be sacrificed to
//! itself, which ends its use, and one with {T} in its cost is used once.
//!
//! Implements: none. Counts outlet mana in the payability check of CR 605.3a.
//!
//! [CR 605.3a]: https://yawgatog.com/resources/magic-rules/#R6053a

use std::collections::BTreeSet;
use vellum_card::mana::SymbolCount;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::bitboard::Bitboard;
use crate::card::{Ability, CostAction, ManaCost, ManaSet, ObjectAbility};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::{Capability, FaceFacts, GameTable, outlet_part, outlet_takes};

use super::super::changes::{self, Product};
use super::super::outlet::outlet_candidates;
use super::super::remembered::Paying;
use super::super::sources::{
    Sources, abilities_if, allowed, can_tap, controlled, sacrifice_without_tap,
};
use super::super::{KINDS, max_extras};
use super::{RichSupply, each_units_payment, pays_from_units};

mod prices;
mod several;
use several::merge_supply;
mod untappers;
use untappers::{Untappers, untappers};

/// One outlet mana ability that a player could activate now, and the permanents it could take.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Outlet<L: Layout> {
    /// The permanent whose ability it is.
    pub(crate) slot: L::Slot,
    pub(crate) ability: ObjectAbility,
    pub(crate) printed: &'static Ability,
    /// Whether its cost has {T}, which taps the outlet itself.
    taps_self: bool,
    /// Whether its cost sacrifices the permanent chosen, or taps it.
    action: CostAction,
    /// How many permanents its cost takes ([`outlet_takes`]): more than one only to tap them.
    pub(crate) takes: u32,
    /// The permanents its cost may take now.
    pub(crate) fodder: Bitboard<L::Slot>,
}

impl<L: Layout> Outlet<L> {
    /// The kinds of mana the ability may add, a bit per [`crate::card::ManaColor`]: one kind,
    /// or any color, chosen as it is activated.
    pub(crate) fn kinds(&self) -> u8 {
        self.printed.produces().colors
    }

    /// Whether the outlet sacrifices the permanent it takes, rather than tapping it.
    pub(crate) fn sacrifices(&self) -> bool {
        self.action == CostAction::Sacrifice
    }
}

/// The outlet mana abilities `player` could activate now on the permanents they control but
/// `exclude`, each with the permanents but `exclude` that its cost may take. Empty in a game
/// whose cards have none. Out of line: asked only in a game with priced mana abilities.
#[cold]
#[inline(never)]
pub(crate) fn outlets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    exclude: Bitboard<L::Slot>,
) -> Vec<Outlet<L>> {
    let mut out = Vec::new();
    let locked = super::super::sources::locked(s, t, player);
    let exclude = if locked.is_empty() {
        exclude
    } else {
        exclude
            | controlled(s, player)
                .filter(|&(slot, d)| locked.stops(slot, d))
                .map(|(slot, _)| slot)
                .collect()
    };
    for (slot, d) in controlled(s, player) {
        if exclude.contains(slot) {
            continue;
        }
        for (ability, a) in abilities_if(s, t, slot, FaceFacts::has_mana_beyond_tap) {
            let Some((action, chosen)) = outlet_part(a) else {
                continue;
            };
            let taps_self = a.cost().does(CostAction::Tap);
            if (taps_self && !can_tap(s, player, slot, d))
                || !allowed(s, t, slot, a, player, || s.ability_words(slot, ability))
            {
                continue;
            }
            let fodder =
                outlet_candidates(s, t, player, slot, ability, a, action, &chosen) & !exclude;
            let takes = outlet_takes(&chosen);
            if s.count_objects(fodder) < takes.into() {
                continue;
            }
            out.push(Outlet {
                slot,
                ability,
                printed: a,
                taps_self,
                action,
                takes,
                fodder,
            });
        }
    }
    out
}

/// Whether `player` can pay `cost` with none of `exclude` for what `paying` is for, activating
/// outlets in some order as well as their other mana abilities. `false` at once where they
/// control no outlet that could take a permanent.
#[cold]
#[inline(never)]
pub(in crate::mana) fn pays_through_outlets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost<impl vellum_kernel::UnsignedNumber, impl SymbolCount>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
) -> Result<bool, Full> {
    let outlets = outlets(s, t, player, exclude);
    if outlets.is_empty() {
        return Ok(false);
    }
    let has_changes = t.can(Capability::ManaChanges) && s.has_mana_changes();
    let products: Vec<OutletProduct> = outlets
        .iter()
        .map(|o| outlet_product(s, t, o, has_changes))
        .collect::<Result<_, _>>()?;
    let mut pool = RichSupply::NONE;
    for (k, &n) in s.player(player).mana().amounts().iter().enumerate() {
        pool.add(1 << k, vellum_kernel::Number::to_i64(n));
    }
    let search = Search {
        s,
        t,
        player,
        cost: cost
            .map_generic(vellum_kernel::UnsignedNumber::to_u64)
            .try_map_symbols()
            .expect("wide symbols fit"),
        exclude,
        paying,
        sources: Sources::of(s, t, player, exclude, paying)?,
        outlets: &outlets,
        products: &products,
        plain: Vec::new(),
        tapped_mana: Vec::new(),
        untappers: untappers(s, t, player, exclude, &outlets),
    };
    let search = Search {
        plain: search.plain_groups(),
        tapped_mana: search.tapped_mana(),
        ..search
    };
    // The bound counts no mana from {Q}, so the search alone answers where there is any.
    if search.untappers.each.is_empty() {
        let (most, counted) = search.most(&pool);
        if !search.rest_pays(&most, &RichSupply::NONE, counted, Bitboard::EMPTY)? {
            return Ok(false);
        }
    }
    let mut seen = BTreeSet::new();
    search.dfs(
        Bitboard::EMPTY,
        Bitboard::EMPTY,
        &pool,
        &RichSupply::NONE,
        &mut seen,
    )
}

/// The mana a permanent makes with its own mana abilities ([`Search::own_taps`]): the most
/// one makes, the kinds they make, and whether each sacrifices the permanent.
#[derive(Clone, Copy)]
struct OwnMana {
    amount: u8,
    kinds: u8,
    consumed: bool,
}

/// What one outlet adds when activated, after any live mana-changing effects on its tap.
struct OutletProduct {
    /// Union of kinds the outlet's own (or replacement) mana may add, for [`Search::most`].
    most_kinds: u8,
    /// Maximum amount of that mana (including triggered type-produced additions), for
    /// [`Search::most`].
    most_amount: u64,
    /// Fixed triggered additions, for [`Search::most`].
    fixed: [u64; KINDS],
    /// Any-color triggered additions (`Added::AnyColor`), for [`Search::most`].
    any_color: u64,
    /// Each distinct supply delta activating the outlet can add to the pool.
    outcomes: Vec<RichSupply>,
}

/// Computes what outlet `o` can add when activated, applying live mana-changing effects
/// (see [CR 106.12]) when `o`'s cost includes {T}.
///
/// [CR 106.12]: https://yawgatog.com/resources/magic-rules/#R10612
fn outlet_product<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    o: &Outlet<L>,
    has_changes: bool,
) -> Result<OutletProduct, Full> {
    let base = o.printed.produces();
    if !o.taps_self || !has_changes {
        return Ok(OutletProduct {
            most_kinds: base.colors,
            most_amount: u64::from(base.amount),
            fixed: [0; KINDS],
            any_color: 0,
            outcomes: Search::<L>::add_mana(base, &RichSupply::NONE),
        });
    }
    let changes = changes::matching(s, t, o.slot)?;
    let products = if changes.can_replace() {
        changes.products(u64::from(base.amount))
    } else {
        vec![Product {
            mana: None,
            multiplier: changes.multiplier,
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
    let mut most_kinds = 0;
    let mut most_amount = 0u64;
    let mut outcomes = Vec::new();
    for product in products {
        let (colors, amount) = match product.mana {
            Some(mana) => (
                mana.colors,
                u64::from(mana.amount)
                    .checked_mul(product.multiplier)
                    .ok_or(Full::here())?,
            ),
            None => (
                base.colors,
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
        most_kinds |= colors;
        most_amount = most_amount.max(total);
        if colors.is_power_of_two() || total == 1 {
            let mut d = base_delta;
            d.add(colors, total_i64);
            if !outcomes.contains(&d) {
                outcomes.push(d);
            }
        } else {
            for k in 0..KINDS {
                let bit = 1u8 << k;
                if colors & bit != 0 {
                    let mut d = base_delta;
                    d.add(bit, total_i64);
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
        fixed: changes.fixed,
        any_color: changes.any_color,
        outcomes,
    })
}

/// The fixed inputs of one [`pays_through_outlets`].
struct Search<'a, L: Layout> {
    s: &'a State<L>,
    t: &'a GameTable,
    player: Seat,
    cost: ManaCost<u64, u64>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
    /// The sources with nothing used, for what a permanent makes when it is tapped for its
    /// own mana before it is sacrificed.
    sources: Sources<L>,
    outlets: &'a [Outlet<L>],
    /// What each outlet in `outlets` adds when activated, parallel to `outlets`.
    products: &'a [OutletProduct],
    /// The permanents the outlets could take that add nothing to a payment but what an outlet
    /// makes of them, grouped by the outlets that could take them ([`Search::plain_groups`]).
    plain: Vec<Bitboard<L::Slot>>,
    /// The permanents an outlet could tap whose own mana ability sacrifices them without {T}
    /// ([`sacrifice_without_tap`]), and the mana it makes, so that one the search has tapped
    /// can still be sacrificed for it ([`Search::tapped_mana`]).
    tapped_mana: Vec<(L::Slot, ManaSet)>,
    /// The permanents whose mana ability with {Q} the search activates itself.
    untappers: Untappers<L>,
}

/// A position of the search: the permanents sacrificed, those tapped, the mana that may pay a
/// price or the cost, and the mana that pays only the cost.
type Position<L> = (
    Vec<<L as Layout>::Slot>,
    Vec<<L as Layout>::Slot>,
    RichSupply,
    RichSupply,
);

impl<L: Layout> Search<'_, L> {
    /// More mana than any order of activations makes, beside the payer's other sources: the
    /// units to add to them, and the permanents whose own mana those units already count, which
    /// the other sources leave out. Each permanent an outlet could take is tapped by the outlet
    /// that taps one for the most mana or for its own mana, whichever makes more, since either
    /// taps it, and then sacrificed to the outlet that sacrifices one for the most, or to its
    /// own mana ability if that sacrifices it and makes more. Each unit is any kind those make,
    /// and each outlet whose cost has {T} counts once.
    ///
    /// Where this says the cost is payable and no order of activations pays it, the search
    /// tries every set of permanents the outlets could take. Three looser bounds did that: one
    /// counted Phyrexian Altar's mana as colorless, so a cost with {C} beside 37 creatures got
    /// through; one counted 21 Treasures both tapped by Urza, Lord High Artificer and
    /// tapped for their own mana; and one counted four Eldrazi Spawn both sacrificed to the
    /// Altar and sacrificed for their own {C}. Each held millions of positions, gigabytes, in
    /// a search's rollout.
    fn most(&self, pool: &RichSupply) -> (RichSupply, Bitboard<L::Slot>) {
        let best = |action, slot| {
            (self.outlets.iter())
                .filter(|o| !o.taps_self && o.action == action && o.fodder.contains(slot))
                .fold((0u8, 0u8), |(best, kinds), o| {
                    (best.max(o.printed.produces().amount), kinds | o.kinds())
                })
        };
        let mut most = *pool;
        let mut counted = Bitboard::EMPTY;
        let fodder = (self.outlets.iter()).fold(Bitboard::EMPTY, |all, o| all | o.fodder);
        for slot in fodder.sorted(|slot| slot) {
            let (sacrificed, sacrificed_kinds) = best(CostAction::Sacrifice, slot);
            let (tapped, kinds) = best(CostAction::Tap, slot);
            match self.own_taps(slot) {
                // Its own mana ability sacrifices it, as an Eldrazi Spawn's does, so it adds
                // that mana or goes to an outlet that sacrifices, never both.
                Some(own) if own.consumed => {
                    most.add(
                        sacrificed_kinds | own.kinds,
                        sacrificed.max(own.amount).into(),
                    );
                    most.add(kinds, tapped.into());
                    counted.insert(slot);
                }
                Some(own) if tapped > 0 => {
                    most.add(sacrificed_kinds, sacrificed.into());
                    most.add(kinds | own.kinds, own.amount.max(tapped).into());
                    counted.insert(slot);
                }
                _ => {
                    most.add(sacrificed_kinds, sacrificed.into());
                    most.add(kinds, tapped.into());
                }
            }
        }
        for (o, prod) in self.outlets.iter().zip(self.products) {
            if o.taps_self {
                if prod.most_amount > 0 {
                    most.add(
                        prod.most_kinds,
                        i64::try_from(prod.most_amount).unwrap_or(i64::MAX),
                    );
                }
                for (k, &n) in prod.fixed.iter().enumerate() {
                    if n > 0 {
                        most.add(1 << k, i64::try_from(n).unwrap_or(i64::MAX));
                    }
                }
                if prod.any_color > 0 {
                    most.add(
                        changes::ANY_COLOR_KINDS,
                        i64::try_from(prod.any_color).unwrap_or(i64::MAX),
                    );
                }
            }
        }
        (most, counted)
    }

    /// The most mana the permanent in `slot` makes when it is tapped for its own mana, where
    /// the classes of sources say it once: `None` where it makes none, or where it is one of
    /// several sources in its slot or has a mana ability with a price, which the other sources
    /// then count as they are.
    fn own_taps(&self, slot: L::Slot) -> Option<OwnMana> {
        if (self.sources.extras.iter()).any(|e| e.members.contains(slot)) {
            return None;
        }
        let mut own: Option<OwnMana> = None;
        for c in (self.sources.classes().iter()).filter(|c| c.members.contains(slot)) {
            if u32::from(c.count()) != c.members.count() {
                return None;
            }
            own = Some(match own {
                None => OwnMana {
                    amount: c.amount,
                    kinds: c.kinds,
                    consumed: c.is_consumed(),
                },
                Some(o) if c.twin().is_some() => OwnMana {
                    amount: o.amount.max(c.amount),
                    kinds: o.kinds | c.kinds,
                    consumed: o.consumed && c.is_consumed(),
                },
                Some(_) => return None,
            });
        }
        own
    }

    /// The permanents the outlets could take that are no outlet and no source of the payer's
    /// other mana abilities, so that the rest of the payment is the same whichever of them an
    /// outlet takes, grouped by the outlets that could take them. Within a group, which ones
    /// were taken does not matter, only how many, so the search takes the lowest of a group
    /// that is left ([`Search::takes`]). Without the groups, a cost that the first bound lets
    /// through and no order pays was searched over every set of creatures beside Phyrexian
    /// Altar: 143 creatures held the search for an hour and 20 GB.
    fn plain_groups(&self) -> Vec<Bitboard<L::Slot>> {
        let fodder = (self.outlets.iter()).fold(Bitboard::EMPTY, |all, o| all | o.fodder);
        let sources = (self.sources.classes().iter())
            .map(|c| c.members)
            .chain(self.sources.extras.iter().map(|e| e.members))
            .fold(Bitboard::EMPTY, |all, m| all | m);
        let outlets = (self.outlets.iter()).fold(Bitboard::EMPTY, |mut all, o| {
            all.insert(o.slot);
            all
        });
        let mut groups: Vec<(Vec<bool>, Bitboard<L::Slot>)> = Vec::new();
        let untappers = self.untappers.all;
        for slot in (fodder & !sources & !outlets & !untappers).sorted(|slot| slot) {
            let takers: Vec<bool> = (self.outlets.iter())
                .map(|o| o.fodder.contains(slot))
                .collect();
            match groups.iter_mut().find(|(k, _)| *k == takers) {
                Some((_, group)) => group.insert(slot),
                None => groups.push((takers, Bitboard::single(slot))),
            }
        }
        groups.into_iter().map(|(_, group)| group).collect()
    }

    /// The permanents [`Search::tapped_mana`] lists: those an outlet or [`tap_for_price`] could
    /// tap, as fodder or by its own {T}, that have a mana ability that sacrifices them and has
    /// no {T} in its cost. The other sources leave out every permanent the search has tapped,
    /// as tapped, so this is the mana such a permanent still makes.
    fn tapped_mana(&self) -> Vec<(L::Slot, ManaSet)> {
        let mut tappable = (self.outlets.iter()).fold(Bitboard::EMPTY, |mut all, o| {
            if o.action == CostAction::Tap {
                all |= o.fodder;
            }
            if o.taps_self {
                all.insert(o.slot);
            }
            all
        });
        if self.t.can(Capability::SacrificeAlternative) {
            for c in self.sources.classes() {
                if !c.is_consumed() {
                    tappable |= c.members;
                }
            }
        }
        (tappable.sorted(|slot| slot).into_iter())
            .filter_map(|slot| {
                sacrifice_without_tap(self.s, self.t, self.player, slot)
                    .map(|(_, made)| (slot, made))
            })
            .collect()
    }

    /// One permanent of `able` for each that leads to a different payment: of interchangeable
    /// objects ([`collapse`]) the first, and of each group of [`Search::plain_groups`] the
    /// lowest.
    fn takes(&self, able: Bitboard<L::Slot>) -> Bitboard<L::Slot> {
        let plain = (self.plain.iter()).fold(Bitboard::EMPTY, |all, &g| all | g);
        // A permanent the search untaps is not interchangeable with its twin: one may have
        // been tapped and untapped already.
        let untappers = self.untappers.all;
        let mut takes = collapse(self.s, able & !plain & !untappers) | (able & untappers);
        for &group in &self.plain {
            if let Some(lowest) = (able & group).min(|slot| slot) {
                takes.insert(lowest);
            }
        }
        takes
    }

    /// Whether the cost is paid from `pool` and `restricted` and the other mana abilities of
    /// the permanents not in `gone`, with permanents in `tapped` unable to tap for {T} but
    /// still able to activate non-{T} counter-removing mana abilities.
    fn rest_pays(
        &self,
        pool: &RichSupply,
        restricted: &RichSupply,
        gone: Bitboard<L::Slot>,
        tapped: Bitboard<L::Slot>,
    ) -> Result<bool, Full> {
        let mut sources = Sources::of(
            self.s,
            self.t,
            self.player,
            self.exclude | gone | tapped,
            self.paying,
        )?;
        let tapped_alive = tapped & !gone;
        if !tapped_alive.is_empty() {
            for extra in &self.sources.extras {
                if extra.repeats && !(extra.members & tapped_alive).is_empty() {
                    if sources.extras.len() >= max_extras::<L>() {
                        return Err(Full::here());
                    }
                    sources.extras.push(extra.clone());
                }
            }
        }
        pays_from_units(pool, &sources, restricted, self.cost)
    }

    fn dfs(
        &self,
        gone: Bitboard<L::Slot>,
        tapped: Bitboard<L::Slot>,
        pool: &RichSupply,
        restricted: &RichSupply,
        seen: &mut BTreeSet<Position<L>>,
    ) -> Result<bool, Full> {
        let position = (
            gone.sorted(|slot| slot),
            tapped.sorted(|slot| slot),
            *pool,
            *restricted,
        );
        if !seen.insert(position) {
            return Ok(false);
        }
        if self.rest_pays(pool, restricted, gone, tapped)? {
            return Ok(true);
        }
        // A permanent tapped so far, left out of the other sources, sacrificed for its own mana
        // by an ability whose cost has no {T}.
        for &(x, made) in &self.tapped_mana {
            if !tapped.contains(x) || gone.contains(x) {
                continue;
            }
            let mut next_gone = gone;
            next_gone.insert(x);
            for p in Self::add_mana(made, pool) {
                if self.dfs(next_gone, tapped, &p, restricted, seen)? {
                    return Ok(true);
                }
            }
        }
        if self.untap(gone, tapped, pool, restricted, seen)? {
            return Ok(true);
        }
        for (i, o) in self.outlets.iter().enumerate() {
            if gone.contains(o.slot) || (o.taps_self && tapped.contains(o.slot)) {
                continue;
            }
            if o.takes > 1 {
                if self.tap_several(i, gone, tapped, pool, restricted, seen)? {
                    return Ok(true);
                }
                continue;
            }
            let mut able = o.fodder & !gone;
            if o.action == CostAction::Tap {
                able &= !tapped;
            }
            let takes = self.takes(able & !tapped) | self.takes(able & tapped);
            for x in takes.sorted(|slot| slot) {
                let mut next_gone = gone;
                let mut next_tapped = tapped;
                if o.action == CostAction::Sacrifice {
                    next_gone.insert(x);
                } else {
                    next_tapped.insert(x);
                }
                if o.taps_self {
                    next_tapped.insert(o.slot);
                }
                // Tapped for its own mana first, where it can be: only before it is
                // sacrificed, never when the outlet's own {T} taps it.
                let first = o.action == CostAction::Sacrifice
                    && !tapped.contains(x)
                    && !(o.taps_self && x == o.slot);
                let mut starts = vec![(*pool, *restricted)];
                if first {
                    self.own_mana(x, pool, restricted, &mut starts)?;
                }
                if o.action == CostAction::Sacrifice {
                    self.own_repeated_mana(x, &mut starts)?;
                }
                for (p, r) in starts {
                    let mut found = false;
                    for delta in &self.products[i].outcomes {
                        let p = merge_supply(&p, delta);
                        if self.dfs(next_gone, next_tapped, &p, &r, seen)? {
                            found = true;
                            break;
                        }
                    }
                    if found {
                        return Ok(true);
                    }
                }
            }
        }
        Ok(false)
    }

    /// Adds to `out` each way the permanent in `slot` could add its own mana before it is
    /// sacrificed: a source's one tap, unless tapping it sacrifices it or its mana pays only a
    /// spell, or one activation of a mana ability the classes cannot say, its price paid from
    /// `pool`.
    fn own_mana(
        &self,
        slot: L::Slot,
        pool: &RichSupply,
        restricted: &RichSupply,
        out: &mut Vec<(RichSupply, RichSupply)>,
    ) -> Result<(), Full> {
        if let Some(c) =
            (self.sources.classes().iter()).find(|c| !c.is_twin() && c.members.contains(slot))
        {
            if !c.is_consumed() && !c.is_restricted() {
                let mut p = *pool;
                p.add(c.kinds, c.amount.into());
                out.push((p, *restricted));
            }
            return Ok(());
        }
        let Some(extra) =
            (self.sources.extras.iter()).find(|e| !e.repeats && e.members.contains(slot))
        else {
            return Ok(());
        };
        for act in extra.activations.iter().filter(|a| !a.consumed) {
            each_units_payment(pool, act.price, &mut |left| {
                act.each_units_split(&left, restricted, &mut |p, r| {
                    out.push((p, r));
                    Ok(true)
                })
            })?;
        }
        Ok(())
    }

    /// Applies any counter-removing mana ability without {T} on `slot` up to its counter count
    /// before `slot` is sacrificed. One with a mana price may also be left out, as its price
    /// may be needed elsewhere.
    fn own_repeated_mana(
        &self,
        slot: L::Slot,
        starts: &mut Vec<(RichSupply, RichSupply)>,
    ) -> Result<(), Full> {
        for extra in self
            .sources
            .extras
            .iter()
            .filter(|e| e.repeats && e.members.contains(slot))
        {
            if extra.count == 0 {
                continue;
            }
            let mut next = Vec::new();
            for &(p, r) in starts.iter() {
                for act in extra.activations.iter().filter(|a| !a.consumed) {
                    if !act.price.is_zero() {
                        if !next.contains(&(p, r)) {
                            next.push((p, r));
                        }
                        each_units_payment(&p, act.price, &mut |left| {
                            act.each_units_split(&left, &r, &mut |np, nr| {
                                if !next.contains(&(np, nr)) {
                                    next.push((np, nr));
                                }
                                Ok(true)
                            })
                        })?;
                        continue;
                    }
                    if act
                        .terms()
                        .iter()
                        .all(|t| t.kinds.is_power_of_two() || !t.uniform || t.amount.to_u64() <= 1)
                        && act.type_produced.is_zero()
                    {
                        let mut p2 = p;
                        let mut r2 = r;
                        let dst = if act.restricted { &mut r2 } else { &mut p2 };
                        for t in act.terms() {
                            let n = i64::from(extra.count)
                                .checked_mul(t.amount.to_i64())
                                .ok_or(Full::here())?;
                            dst.add(t.kinds, n);
                        }
                        if !next.contains(&(p2, r2)) {
                            next.push((p2, r2));
                        }
                    } else {
                        let mut cur = vec![(p, r)];
                        for _ in 0..extra.count {
                            let mut step = Vec::new();
                            for (cp, cr) in &cur {
                                act.each_units_split(cp, cr, &mut |np, nr| {
                                    if !step.contains(&(np, nr)) {
                                        step.push((np, nr));
                                    }
                                    Ok(true)
                                })?;
                            }
                            cur = step;
                        }
                        for pair in cur {
                            if !next.contains(&pair) {
                                next.push(pair);
                            }
                        }
                    }
                }
            }
            if !next.is_empty() {
                *starts = next;
            }
        }
        Ok(())
    }

    /// The pools after `product` is added to `pool`: one for each kind it could add, where its
    /// mana is all one kind chosen from several.
    fn add_mana(product: ManaSet, pool: &RichSupply) -> Vec<RichSupply> {
        let amount = u16::from(product.amount);
        if product.colors.is_power_of_two() || product.amount == 1 {
            let mut p = *pool;
            p.add(product.colors, amount.into());
            return vec![p];
        }
        (0..6)
            .map(|k| 1u8 << k)
            .filter(|k| product.colors & k != 0)
            .map(|k| {
                let mut p = *pool;
                p.add(k, amount.into());
                p
            })
            .collect()
    }
}
