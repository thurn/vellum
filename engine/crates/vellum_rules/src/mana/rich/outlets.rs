//! What outlets could add to a payment: mana abilities whose cost takes objects their controller
//! chooses ([`outlet_part`]), as "Sacrifice an artifact: Add {C}{C}" and "Discard a card: Add
//! {B}" do. The solver does not plan them, since which permanent is given up is a choice with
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
//! itself, which ends its use, and one whose cost has {T} or sacrifices the outlet is used once.
//! A card taken from a hand or graveyard is gone as a permanent sacrificed is. Of the objects that
//! lead to the same payment only one is tried ([`Search::plain_groups`]), so a hand of cards that
//! make no mana counts as one card taken some number of times. An outlet with a choice
//! of costs, as "{T}, Forage" has, is one [`Outlet`] for each way to pay it. An outlet whose
//! controller chooses who gets its mana counts as though the payer chose themselves.
//!
//! Implements: none. Counts outlet mana in the payability check of CR 605.3a.
//!
//! [CR 605.3a]: https://yawgatog.com/resources/magic-rules/#R6053a

use std::cell::Cell;
use std::collections::BTreeSet;
use vellum_card::mana::SymbolCount;

use crate::bitboard::Bitboard;
use crate::card::{Ability, Chosen, CostAction, Limit, ManaCost, ManaSet, ObjectAbility};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::{
    Capability, FaceFacts, GameTable, OutletMana, evidence_taken, follows_the_paid, outlet_mana,
    outlet_part, outlet_takes,
};

use super::super::changes;
use super::super::limits::used_up;
use super::super::max_extras;
use super::super::outlet::{enough, kinds, outlet_candidates, removes_a_permanent};
use super::super::raised::outlet_has_price;
use super::super::remembered::Paying;
use super::super::sources::{
    Sources, abilities_if, allowed, can_tap, controlled, has_abilities_if, sacrifice_without_tap,
};
use super::{RichSupply, each_units_payment, pays_from_units};
mod first;
mod prices;
mod products;
use products::Products;
mod several;
pub(in crate::mana) use several::{pays_through_outlets, pays_with_outlets};
mod substitutes;
pub(in crate::mana) use substitutes::{Pays, Substitutes, pays_with_outlets_and_objects};
mod untappers;
use untappers::{Untappers, untappers};

/// One way to pay the cost of an outlet mana ability that a player could activate now, and the
/// objects it could take.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Outlet<L: Layout> {
    /// The permanent whose ability it is.
    pub(crate) slot: L::Slot,
    pub(crate) ability: ObjectAbility,
    pub(crate) printed: &'static Ability,
    /// Whether its cost has {T}, which taps the outlet itself.
    taps_self: bool,
    /// Whether its cost also sacrifices the outlet itself.
    sacrifices_self: bool,
    /// Whether it can be activated only once, or only once each turn, so that one payment
    /// activates it once at most.
    limited: bool,
    /// Whether its cost sacrifices the permanent chosen, taps it, or exiles or discards a card.
    pub(crate) action: CostAction,
    /// What its cost takes.
    pub(crate) chosen: Chosen,
    /// How many objects its cost takes ([`outlet_takes`]): more than one only to tap or exile
    /// them, the fewest where it collects evidence ([`Outlet::evidence`]), and none where the
    /// payer chooses only who gets its mana.
    pub(crate) takes: u32,
    /// The objects its cost may take now.
    pub(crate) fodder: Bitboard<L::Slot>,
}

impl<L: Layout> Outlet<L> {
    /// The kinds of mana the player chooses among as they activate it ([`kinds`]).
    pub(crate) fn kinds(&self) -> u8 {
        kinds(self.printed)
    }

    /// What decides how much mana the outlet adds as it takes the object in `slot`: the object's
    /// mana value where that says how much mana it adds ([`OutletMana::ManaValue`]), and else nothing, 0.
    pub(crate) fn value(&self, s: &State<L>, t: &GameTable, slot: L::Slot) -> u64 {
        if matches!(
            outlet_mana(self.printed),
            Some(OutletMana::ManaValue { .. })
        ) {
            s.mana_value(t, slot)
        } else {
            0
        }
    }

    /// Whether one payment activates it once at most, as its cost uses up the outlet.
    fn uses_itself_up(&self) -> bool {
        self.taps_self || self.sacrifices_self
    }

    /// The permanents its cost sacrifices or exiles, or could.
    pub(crate) fn sacrificed(&self) -> Bitboard<L::Slot> {
        let mut all = if self.removes_a_permanent() {
            self.fodder
        } else {
            Bitboard::EMPTY
        };
        if self.sacrifices_self {
            all.insert(self.slot);
        }
        all
    }

    /// The evidence its cost collects, if it does: its player exiles cards until they reach it.
    pub(crate) fn evidence(&self) -> Option<u8> {
        evidence_taken(&self.chosen)
    }

    /// Whether the outlet takes a permanent off the battlefield, sacrificed or exiled, rather than
    /// tapping it. The permanent may make mana of its own first.
    pub(crate) fn removes_a_permanent(&self) -> bool {
        removes_a_permanent(self.action, &self.chosen)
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
    for (slot, d) in controlled(s, player) {
        // A permanent whose mana abilities are banned may still be what another's cost takes.
        if exclude.contains(slot)
            || locked.stops(slot, d)
            || !has_abilities_if(s, t, slot, FaceFacts::has_mana_beyond_tap)
        {
            continue;
        }
        for (ability, a) in abilities_if(s, t, slot, FaceFacts::has_mana_beyond_tap) {
            let Some(cost) = outlet_part(a) else {
                continue;
            };
            let taps_self = a.cost().does(CostAction::Tap);
            // One with a mana price, of its own or that a static ability gives it, is activated at
            // priority alone, where the price is paid first.
            // So is one that makes what the permanent it sacrifices could.
            if outlet_has_price(s, t, player, slot, a)
                || follows_the_paid(a)
                || (taps_self && !can_tap(s, t, player, slot, d))
                || !allowed(s, t, slot, a, player, || s.ability_words(t, slot, ability))
                || used_up(s, t, slot, ability, a)
            {
                continue;
            }
            for (action, chosen) in cost.ways() {
                let fodder =
                    outlet_candidates(s, t, player, slot, ability, a, action, &chosen) & !exclude;
                let takes = outlet_takes(&chosen);
                let without = crate::mana::outlet::removes_self(a, action).then_some(slot);
                if !enough(s, t, &chosen, fodder, without) {
                    continue;
                }
                out.push(Outlet {
                    slot,
                    ability,
                    printed: a,
                    taps_self,
                    sacrifices_self: a.cost().does(CostAction::Sacrifice),
                    limited: s.activation_limit(t, ability, a) != Limit::None,
                    action,
                    chosen,
                    takes,
                    fodder,
                });
            }
        }
    }
    out
}

/// [`outlets`] for a payment of what `paying` is for: none takes a card it spares
/// ([`Paying::spared`]), nor moves a permanent that the cost has yet to move
/// ([`Paying::moved`]), though one may still tap that permanent.
pub(crate) fn outlets_for<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
) -> Vec<Outlet<L>> {
    // Its mana is not made by a permanent of the subtype whose mana alone pays. One paid with the
    // mana of lands alone offers them: the rule change that bans the others locks them.
    if !t.can(Capability::ManaOutlet) || paying.limits_sources() {
        return Vec::new();
    }
    let mut out = outlets(s, t, player, exclude | paying.spared_cards());
    if let Some((one, other)) = paying.moved() {
        let moved = Bitboard::single(one) | Bitboard::single(other);
        out.retain_mut(|o| {
            if o.action == CostAction::Tap {
                return true;
            }
            o.fodder &= !moved;
            let without = o.sacrifices_self.then_some(o.slot);
            enough(s, t, &o.chosen, o.fodder, without)
        });
    }
    out
}

/// [`pays_through_outlets`], taking each stack of tokens at most once.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn pays_unstacked<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost<impl vellum_kernel::UnsignedNumber, impl SymbolCount>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
    substitutes: Option<Substitutes<'_, L>>,
) -> Result<bool, Full> {
    // The activation of an outlet may be the first of an artifact this turn, so the search counts
    // on no mana ability being the first for less, and then on each that could be in turn.
    let firsts = if t.can(Capability::PricedMana)
        && super::super::firsts::FirstPrices::of(s, t, player, paying).is_live()
    {
        Sources::of(s, t, player, exclude, paying)?.extras
    } else {
        Vec::new()
    };
    let paying = if firsts.is_empty() {
        paying
    } else {
        paying.with_artifact_begun(true)
    };
    // This search doesn't ask that each mana made is spent ([`Paying::spends_all_made`]).
    if paying.spends_all_made() {
        return Ok(false);
    }
    let mut outlets = outlets_for(s, t, player, exclude, paying);
    outlets.retain(|o| products::may_pay(s, t, o, paying));
    if outlets.is_empty() {
        return Ok(false);
    }
    let has_changes = t.can(Capability::ManaChanges) && s.has_mana_changes();
    let products: Vec<Products<L::Slot>> = outlets
        .iter()
        .map(|o| Products::of(s, t, o, has_changes))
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
        substitutes,
        sources: Sources::of(s, t, player, exclude, paying)?,
        outlets: &outlets,
        products: &products,
        plain: Vec::new(),
        tapped_mana: Vec::new(),
        untappers: untappers(s, t, player, exclude, &outlets),
        used: Cell::new(0),
    };
    let search = Search {
        plain: search.plain_groups(),
        tapped_mana: search.tapped_mana(),
        ..search
    };
    let mut seen = BTreeSet::new();
    let none = Bitboard::EMPTY;
    Ok(
        search.pays_from(none, none, &pool, &RichSupply::NONE, &mut seen)?
            || (!firsts.is_empty() && search.pays_after_first(&firsts, &pool, &mut seen)?),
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

/// The fixed inputs of one [`pays_unstacked`].
struct Search<'a, L: Layout> {
    s: &'a State<L>,
    t: &'a GameTable,
    player: Seat,
    cost: ManaCost<u64, u64>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
    substitutes: Option<Substitutes<'a, L>>,
    /// The sources with nothing used, for what a permanent makes when it is tapped for its
    /// own mana before it is sacrificed.
    sources: Sources<L>,
    outlets: &'a [Outlet<L>],
    /// What each outlet in `outlets` adds when activated, parallel to `outlets`.
    products: &'a [Products<L::Slot>],
    /// The permanents the outlets could take that add nothing to a payment but what an outlet
    /// makes of them, grouped by the outlets that could take them ([`Search::plain_groups`]).
    plain: Vec<Bitboard<L::Slot>>,
    /// The permanents an outlet could tap whose own mana ability sacrifices them without {T}
    /// ([`sacrifice_without_tap`]), and the mana it makes, so that one the search has tapped
    /// can still be sacrificed for it ([`Search::tapped_mana`]).
    tapped_mana: Vec<(L::Slot, ManaSet)>,
    /// The permanents whose mana ability with {Q} the search activates itself.
    untappers: Untappers<L>,
    /// The limited outlets ([`Outlet::limited`]) that the order being tried has activated, a bit
    /// for each by its place in `outlets`. An outlet with several ways to pay has a place for
    /// each ([`Search::used_with`]).
    used: Cell<u64>,
}

/// The value of an object to each outlet that can take it, and what it pays in place of mana
/// ([`Substitutes::sort`]).
type Takers = (Vec<Option<u64>>, (u64, u8));

/// A position of the search: the permanents sacrificed, those tapped, the mana that may pay a
/// price or the cost, the mana that pays only the cost, and the limited outlets activated.
type Position<L> = (
    Vec<<L as Layout>::Slot>,
    Vec<<L as Layout>::Slot>,
    RichSupply,
    RichSupply,
    u64,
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
        // The outlets that tap the permanent, or those that take it away: sacrifice it, or exile or
        // discard a card.
        let best = |taps: bool, slot| {
            (self.outlets.iter().zip(self.products))
                .filter(|(o, _)| {
                    !o.uses_itself_up()
                        && (o.action == CostAction::Tap) == taps
                        && o.fodder.contains(slot)
                })
                .fold((0i64, 0u8), |(best, kinds), (o, products)| {
                    let product = products.at(o.value(self.s, self.t, slot));
                    let amount = i64::try_from(product.most_amount).unwrap_or(i64::MAX);
                    (best.max(amount), kinds | product.most_kinds)
                })
        };
        let mut most = *pool;
        let mut counted = Bitboard::EMPTY;
        let fodder = (self.outlets.iter()).fold(Bitboard::EMPTY, |all, o| all | o.fodder);
        for slot in fodder.one_per_stack().sorted(|slot| slot) {
            let (sacrificed, sacrificed_kinds) = best(false, slot);
            let (tapped, kinds) = best(true, slot);
            match self.own_taps(slot) {
                // Its own mana ability sacrifices it, as an Eldrazi Spawn's does, so it adds
                // that mana or goes to an outlet that sacrifices, never both.
                Some(own) if own.consumed => {
                    most.add(
                        sacrificed_kinds | own.kinds,
                        sacrificed.max(own.amount.into()),
                    );
                    most.add(kinds, tapped);
                    counted.insert(slot);
                }
                Some(own) if tapped > 0 => {
                    most.add(sacrificed_kinds, sacrificed);
                    most.add(kinds | own.kinds, tapped.max(own.amount.into()));
                    counted.insert(slot);
                }
                _ => {
                    most.add(sacrificed_kinds, sacrificed);
                    most.add(kinds, tapped);
                }
            }
        }
        for (o, products) in self.outlets.iter().zip(self.products) {
            let prod = products.most();
            if o.uses_itself_up() {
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
            if u32::from(c.count()) != c.members.one_per_stack().count() {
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

    /// The objects the outlets could take that are no outlet and no source of the payer's
    /// other mana abilities, so that the rest of the payment is the same whichever of them an
    /// outlet takes, grouped by the outlets that could take them and how much mana each adds for
    /// them ([`Outlet::value`]). Within a group, which ones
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
        let mut groups: Vec<(Takers, Bitboard<L::Slot>)> = Vec::new();
        let untappers = self.untappers.all;
        // Which card collects evidence matters by its mana value.
        let evidence = (self.outlets.iter())
            .filter(|o| o.evidence().is_some())
            .fold(Bitboard::EMPTY, |all, o| all | o.fodder);
        // Sacrificing a permanent that adds mana to an outlet drops its addition.
        let addition_sources =
            (self.products.iter()).fold(Bitboard::EMPTY, |all, p| all | p.addition_sources);
        for slot in (fodder & !sources & !outlets & !untappers & !evidence & !addition_sources)
            .one_per_stack()
            .sorted(|slot| slot)
        {
            let takers = (self.outlets.iter())
                .map(|o| (o.fodder.contains(slot)).then(|| o.value(self.s, self.t, slot)))
                .collect();
            let group = (
                takers,
                self.substitutes
                    .map_or((0, 0), |substitutes| substitutes.sort(self.s, slot)),
            );
            match groups.iter_mut().find(|(k, _)| *k == group) {
                Some((_, group)) => group.insert(slot),
                None => groups.push((group, Bitboard::single(slot))),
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
        (tappable.one_per_stack().sorted(|slot| slot).into_iter())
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
        cost: ManaCost<u64, u64>,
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
            // The clones keep the bound the whole board's sources found.
            sources.life = sources.life.or(self.sources.life);
            sources.energy = sources.energy.or(self.sources.energy);
        }
        pays_from_units(pool, &sources, restricted, cost)
    }

    /// [`Search::dfs`], unless more mana than any order of activations makes does not pay.
    fn pays_from(
        &self,
        gone: Bitboard<L::Slot>,
        tapped: Bitboard<L::Slot>,
        pool: &RichSupply,
        restricted: &RichSupply,
        seen: &mut BTreeSet<Position<L>>,
    ) -> Result<bool, Full> {
        // The bound counts no mana from {Q}, so the search alone answers where there is any.
        if self.untappers.each.is_empty() {
            let (most, counted) = self.most(pool);
            // For the bound, all substitutes remain available.
            let (cost, beside) = self.beside_substitutes(restricted, Bitboard::EMPTY);
            if !self.rest_pays(&most, &beside, counted | gone, tapped, cost)? {
                return Ok(false);
            }
        }
        self.dfs(gone, tapped, pool, restricted, seen)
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
            gone.one_per_stack().sorted(|slot| slot),
            tapped.one_per_stack().sorted(|slot| slot),
            *pool,
            *restricted,
            self.used.get(),
        );
        if !seen.insert(position) {
            return Ok(false);
        }
        // The untapped permanents left by the mana abilities pay their part (see CR 118.3).
        let (cost, beside) = self.beside_substitutes(restricted, gone | tapped);
        if self.rest_pays(pool, &beside, gone, tapped, cost)? {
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
            let used = self.used.get();
            let used_with = self.used_with(i)?;
            if used & used_with != 0 {
                continue;
            }
            self.used.set(used | used_with);
            let found = if o.takes != 1 || o.evidence().is_some() {
                self.take_several(i, gone, tapped, pool, restricted, seen)?
            } else {
                self.take_one(i, gone, tapped, pool, restricted, seen)?
            };
            self.used.set(used);
            if found {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The bits of [`Search::used`] that activating the outlet at `i` sets: none for one without a
    /// limit, else those of every way to pay for the same ability.
    fn used_with(&self, i: usize) -> Result<u64, Full> {
        let o = &self.outlets[i];
        if !o.limited {
            return Ok(0);
        }
        let mut bits = 0;
        for (place, other) in self.outlets.iter().enumerate() {
            if (other.slot, other.ability) == (o.slot, o.ability) {
                let place = u32::try_from(place).map_err(|_| Full::here())?;
                bits |= 1u64.checked_shl(place).ok_or(Full::here())?;
            }
        }
        Ok(bits)
    }

    /// Whether the cost is paid after the outlet at `i`, whose cost takes one object, takes one of
    /// those it can and what follows.
    #[allow(clippy::too_many_arguments)]
    fn take_one(
        &self,
        i: usize,
        gone: Bitboard<L::Slot>,
        tapped: Bitboard<L::Slot>,
        pool: &RichSupply,
        restricted: &RichSupply,
        seen: &mut BTreeSet<Position<L>>,
    ) -> Result<bool, Full> {
        let o = &self.outlets[i];
        // A permanent sacrificed and a card exiled or discarded are gone after it.
        let mut able = o.fodder & !gone;
        if o.action == CostAction::Tap {
            able &= !tapped;
        }
        let takes = self.takes(able & !tapped) | self.takes(able & tapped);
        for x in takes.one_per_stack().sorted(|slot| slot) {
            let mut next_gone = gone;
            let mut next_tapped = tapped;
            if o.action == CostAction::Tap {
                next_tapped.insert(x);
            } else {
                next_gone.insert(x);
            }
            if o.taps_self {
                next_tapped.insert(o.slot);
            }
            if o.sacrifices_self {
                next_gone.insert(o.slot);
            }
            let mut starts = vec![(*pool, *restricted)];
            let sacrificed = [
                o.removes_a_permanent().then_some(x),
                o.sacrifices_self.then_some(o.slot),
            ];
            for one in sacrificed.into_iter().flatten() {
                // Tapped for its own mana first, where it can be: only before it is
                // sacrificed, never when the outlet's own {T} taps it.
                if !(tapped.contains(one) || o.taps_self && one == o.slot) {
                    let mut own = Vec::new();
                    for (p, r) in &starts {
                        self.own_mana(one, p, r, &mut own)?;
                    }
                    starts.append(&mut own);
                }
                self.own_repeated_mana(one, &mut starts)?;
            }
            let outcomes = self.products[i].outcomes_for(
                self.s,
                self.t,
                o,
                o.value(self.s, self.t, x),
                next_gone,
            )?;
            for (p, r) in starts {
                let mut found = false;
                for delta in outcomes.iter() {
                    let (p, r) = self.adding(i, &p, &r, delta);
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
        Ok(false)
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
