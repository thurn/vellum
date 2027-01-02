//! The cost of a spell as creatures, artifacts and cards in a graveyard pay it, where its caster
//! may spend other mana on it than its symbols name. Such a permission is only about mana (see
//! [CR 609.4b]): "this affects only how the player may pay a cost. It doesn't change that cost". So
//! a spell with convoke that costs {4}{W} still has one white symbol, which a green creature cannot
//! pay (see [CR 702.51a]): "For each colored mana in this spell's total cost, you may tap an untapped
//! creature of that color you control rather than pay that mana." Delve, improvise and
//! waterbending pay for its four generic mana and no more.
//!
//! [`Spends::on`] turns the symbols that any mana pays into generic mana, which is all a payment
//! with mana alone needs. A payment with objects reads the symbols here instead.
//!
//! Implements: none. The payments that the rules declared by `convoke` and `delve` name.
//!
//! [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b
//! [CR 702.51a]: https://yawgatog.com/resources/magic-rules/#R70251a

use vellum_card::mana::{Hybrid, HybridCounts as _, SymbolCount};
use vellum_kernel::layout::PaymentCost;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::any_mana::Spends;
use super::costs::total_by_symbol;
use super::parts::payable_with_substitutes;
use crate::bitboard::Bitboard;
use crate::card::{ManaColor, ManaCost};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::mana::{self, Funds, Paying};
use crate::state::{Casting, StackEntry, StackItem, State};
use crate::table::{Capability, GameTable};

/// Mana that must be spent on the unpaid part of {X} if mana pays it rather than objects.
/// {X} is still generic mana (see CR 107.4b), so objects tapped or exiled for generic mana
/// pay it first without spending mana (see CR 702.51a, see CR 702.66a, see CR 702.126a).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum RestrictedX<L: Layout> {
    #[default]
    None,
    /// "Spend only <color> mana on X."
    Color { color: ManaColor, needed: L::Mana },
    /// "Spend only <color> or <color> mana on X."
    Pair { pair: u8, needed: L::Mana },
    /// "Spend only colored mana on X. No more than one mana of each color may be spent this way."
    OneOfEach { needed: u8 },
}

impl<L: Layout> RestrictedX<L> {
    #[allow(
        clippy::disallowed_methods,
        reason = "reads the face of the stack entry being paid for"
    )]
    fn of_entry(
        t: &GameTable,
        entry: &StackEntry<L>,
        c: &Casting<L>,
        generic: u64,
    ) -> Result<Self, Full> {
        if !t.can(Capability::SpendOnlyOnX) || generic == 0 {
            return Ok(Self::None);
        }
        let StackItem::Spell {
            card, face, costs, ..
        } = entry.item
        else {
            return Ok(Self::None);
        };
        let face = t.def(card).face(face);
        if let Some(color) = face.x_mana() {
            let announced = entry.x.to_u64().saturating_mul(u64::from(face.cost.x));
            let needed = announced
                .saturating_sub(u64::from(c.substituted))
                .min(generic);
            if needed > 0 {
                let needed = L::Mana::try_from_u64(needed).ok_or_else(Full::here)?;
                return Ok(Self::Color { color, needed });
            }
        } else if let Some(pair) = face.x_colors().and_then(|colors| Hybrid::pair(colors.0)) {
            let announced = entry.x.to_u64().saturating_mul(u64::from(face.cost.x));
            let needed = announced
                .saturating_sub(u64::from(c.substituted))
                .min(generic);
            if needed > 0 {
                let needed = L::Mana::try_from_u64(needed).ok_or_else(Full::here)?;
                let pair = u8::try_from(pair).expect("a hybrid pair");
                return Ok(Self::Pair { pair, needed });
            }
        } else if face.spends_one_of_each_color_on_x(costs) {
            let needed = entry
                .x
                .to_u64()
                .saturating_sub(u64::from(c.substituted))
                .min(generic)
                .min(5);
            if needed > 0 {
                return Ok(Self::OneOfEach {
                    needed: u8::try_from(needed).expect("at most five colors"),
                });
            }
        }
        Ok(Self::None)
    }

    fn is_active(self) -> bool {
        !matches!(self, Self::None)
    }

    fn is_one_of_each(self) -> bool {
        matches!(self, Self::OneOfEach { .. })
    }

    fn needed(self) -> u64 {
        match self {
            Self::None => 0,
            Self::Color { needed, .. } | Self::Pair { needed, .. } => needed.to_u64(),
            Self::OneOfEach { needed } => u64::from(needed),
        }
    }

    fn after_paying_generic(self, paid: u64) -> Self {
        match self {
            Self::None => Self::None,
            Self::Color { color, needed } => {
                let left = needed.to_u64().saturating_sub(paid);
                if left == 0 {
                    Self::None
                } else {
                    Self::Color {
                        color,
                        needed: L::Mana::try_from_u64(left).expect("smaller than needed"),
                    }
                }
            }
            Self::Pair { pair, needed } => {
                let left = needed.to_u64().saturating_sub(paid);
                if left == 0 {
                    Self::None
                } else {
                    Self::Pair {
                        pair,
                        needed: L::Mana::try_from_u64(left).expect("smaller than needed"),
                    }
                }
            }
            Self::OneOfEach { needed } => {
                let left = u64::from(needed).saturating_sub(paid);
                if left == 0 {
                    Self::None
                } else {
                    Self::OneOfEach {
                        needed: u8::try_from(left).expect("at most five colors"),
                    }
                }
            }
        }
    }

    fn reserve_on(self, mut cost: PaymentCost<L>) -> Result<PaymentCost<L>, Full> {
        match self {
            Self::None => Ok(cost),
            Self::Color { color, needed } => {
                let take = needed.min(cost.generic);
                let symbols = &mut cost.symbols[color.index()];
                *symbols = symbols.checked_add(take).ok_or_else(Full::here)?;
                cost.generic -= take;
                Ok(cost)
            }
            Self::Pair { pair, needed } => {
                let take = needed.to_u64().min(cost.generic.to_u64());
                let pair = usize::from(pair);
                let total = cost.hybrid.count(pair).saturating_add(take);
                cost.hybrid = cost
                    .hybrid
                    .try_with_count(pair, total)
                    .ok_or_else(Full::here)?;
                cost.generic -= L::Mana::try_from_u64(take).ok_or_else(Full::here)?;
                Ok(cost)
            }
            Self::OneOfEach { needed } => {
                let take = u64::from(needed).min(cost.generic.to_u64());
                let take = u8::try_from(take).expect("at most five colors");
                cost.generic -= L::Mana::from(take);
                for symbols in cost.symbols.iter_mut().take(usize::from(take)) {
                    *symbols = symbols.checked_add(L::Mana::ONE).ok_or_else(Full::here)?;
                }
                Ok(cost)
            }
        }
    }

    fn ways(self, cost: PaymentCost<L>) -> Vec<PaymentCost<L>> {
        let Self::OneOfEach { needed } = self else {
            return self.reserve_on(cost).into_iter().collect();
        };
        let take = u64::from(needed).min(cost.generic.to_u64());
        let take = u8::try_from(take).expect("at most five colors");
        if take == 0 {
            return vec![cost];
        }
        let mut out = Vec::new();
        for set in 0u8..1 << 5 {
            if set.count_ones() != u32::from(take) {
                continue;
            }
            let mut way = cost;
            way.generic -= L::Mana::from(take);
            let mut ok = true;
            for (color, symbols) in way.symbols.iter_mut().take(5).enumerate() {
                if set & (1 << color) != 0 {
                    if let Some(added) = symbols.checked_add(L::Mana::ONE) {
                        *symbols = added;
                    } else {
                        ok = false;
                        break;
                    }
                }
            }
            if ok {
                out.push(way);
            }
        }
        out
    }
}

/// What is left to pay of a cost, by its own symbols, and the mana that may be spent on them.
#[derive(Clone, Copy)]
pub(super) struct ForObjects<L: Layout> {
    /// The cost as objects pay it.
    pub(super) cost: PaymentCost<L>,
    /// One that hides no symbols where mana pays the same symbols as objects do.
    spends: Spends,
    /// Mana restricted to the unpaid part of {X} when mana pays it rather than objects.
    restricted_x: RestrictedX<L>,
}

impl<L: Layout> ForObjects<L> {
    /// A cost whose symbols mana pays as they say.
    pub(super) fn as_printed(cost: PaymentCost<L>) -> Self {
        ForObjects {
            cost,
            spends: Spends::AsPrinted,
            restricted_x: RestrictedX::None,
        }
    }

    /// `cost`, by its own symbols, on which its payer may spend the mana that `spends` says.
    /// Colorless mana that pays colored symbols leaves the symbols in the cost, so objects read
    /// them there.
    pub(super) fn of(
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        cost: PaymentCost<L>,
        spends: Spends,
    ) -> Self {
        if spends == Spends::SnowAnyColor || (cost.phyrexian() == 0 && spends.hides_symbols()) {
            ForObjects {
                cost,
                spends,
                restricted_x: RestrictedX::None,
            }
        } else {
            ForObjects::as_printed(
                (spends.on_payment(s, t, player, cost, || Paying::NOTHING)).unwrap_or(cost),
            )
        }
    }

    /// `cost`, what is left to pay with mana of the spell or ability `entry` that `c` casts
    /// ([`super::costs::total_cost`]), or what would be with more generic mana. `symbols` is its total
    /// cost by its own symbols, where `entry` does not say it yet.
    pub(super) fn of_entry(
        s: &State<L>,
        t: &GameTable,
        entry: &StackEntry<L>,
        c: &Casting<L>,
        cost: PaymentCost<L>,
        symbols: Option<PaymentCost<L>>,
    ) -> Result<Self, Full> {
        let spends = entry
            .spell()
            .map_or(Spends::AsPrinted, |spell| Spends::of_spell(s, t, spell));
        // A cost that still has colored symbols is one whose payment with life is not chosen yet.
        let chosen = if spends.hides_only_colors() {
            cost.phyrexian() == 0
        } else {
            !cost.has_colored_symbols()
        };
        let spends_applied = spends.hides_symbols() && chosen;
        let may_restrict_x =
            t.can(Capability::SpendOnlyOnX) && entry.spell().is_some() && !entry.x.is_zero();
        if !spends_applied && !may_restrict_x {
            return Ok(ForObjects::as_printed(cost));
        }
        let symbols = match symbols {
            Some(symbols) => symbols,
            None => total_by_symbol(s, t, entry, c, 0)?,
        }
        .paying_life(0);
        let effective_spends = if spends_applied {
            spends
        } else {
            Spends::AsPrinted
        };
        let generic = if may_restrict_x {
            cost.generic
                .to_u64()
                .saturating_add(cost.payment_symbols())
                .saturating_sub(symbols.payment_symbols())
        } else {
            (cost.generic.to_u64()).saturating_sub(effective_spends.hidden(symbols))
        };
        let restricted_x = RestrictedX::of_entry(t, entry, c, generic)?;
        if !spends_applied && !restricted_x.is_active() {
            return Ok(ForObjects::as_printed(cost));
        }
        let generic = L::Mana::try_from_u64(generic).ok_or_else(Full::here)?;
        let symbols = symbols.map_generic(|_| generic);
        let mut out = ForObjects::of(s, t, c.player, symbols, effective_spends);
        out.restricted_x = restricted_x;
        Ok(out)
    }

    /// The same payment with `cost` left to pay, by its own symbols.
    pub(super) fn left(self, cost: PaymentCost<L>) -> Self {
        let generic_paid = self
            .cost
            .generic
            .to_u64()
            .saturating_sub(cost.generic.to_u64());
        ForObjects {
            cost,
            restricted_x: self.restricted_x.after_paying_generic(generic_paid),
            ..self
        }
    }

    /// `self.cost` with the unpaid part of its restricted {X} reserved for mana, before any
    /// permission to spend other mana on its symbols.
    pub(super) fn with_restricted_x(self) -> Result<PaymentCost<L>, Full> {
        self.restricted_x.reserve_on(self.cost)
    }

    /// Whether mana has several distinct ways to pay the remaining restricted {X}.
    pub(super) fn is_multi_way(self) -> bool {
        self.restricted_x.is_one_of_each()
    }

    /// What is left, as the mana of `player` pays it in `paying`, which is asked for only where
    /// several costs would do.
    #[inline]
    pub(super) fn by_mana(
        self,
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        paying: impl FnOnce() -> Paying<L>,
    ) -> PaymentCost<L> {
        if self.spends == Spends::AsPrinted && !self.restricted_x.is_active() {
            return self.cost;
        }
        let cost = self.restricted_x.reserve_on(self.cost).unwrap_or(self.cost);
        if self.spends == Spends::AsPrinted {
            return cost;
        }
        // A cost too large for the layout as generic mana is too large to pay in it.
        (self.spends.on_payment(s, t, player, cost, paying)).unwrap_or(cost)
    }

    /// The costs that mana can pay what is left as, any of which will do.
    pub(super) fn ways_by_mana(
        self,
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        paying: Paying<L>,
    ) -> Vec<PaymentCost<L>> {
        if !self.restricted_x.is_active() {
            if let Spends::ColorAs { from, to } = self.spends {
                return self.cost.ways_with_color_as(from, to).collect();
            }
            return vec![self.by_mana(s, t, player, || paying)];
        }
        let base = self.restricted_x.ways(self.cost);
        if let Spends::ColorAs { from, to } = self.spends {
            return base
                .into_iter()
                .flat_map(|way| way.ways_with_color_as(from, to))
                .collect();
        }
        if self.spends == Spends::AsPrinted {
            return base;
        }
        base.into_iter()
            .map(|way| (self.spends.on_payment(s, t, player, way, || paying)).unwrap_or(way))
            .collect()
    }

    /// Whether mana and objects see different symbols on this cost.
    pub(super) fn differs(self) -> bool {
        self.spends.hides_symbols() || self.restricted_x.is_active()
    }

    /// Whether what its payer may spend on it is noted on the payment ([`ForObjects::paying`]).
    pub(super) fn is_noted(self) -> bool {
        self.spends == Spends::SnowAnyColor
    }

    /// `paying`, a payment of this cost, with what its payer may spend on it.
    pub(super) fn paying(self, t: &GameTable, paying: Paying<L>) -> Paying<L> {
        self.spends.note(t, paying)
    }

    /// [`ForObjects::paying`] in place, for the search's main path: a payment is large to copy.
    #[inline]
    pub(super) fn note_spending(self, t: &GameTable, paying: &mut Paying<L>) {
        self.spends.note_in(t, paying);
    }

    /// [`Funds::pays_with_objects`] for this cost: an object in `exclude` makes no mana, and pays if
    /// it is one of `objects`.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn pays_with_objects(
        self,
        s: &State<L>,
        t: &GameTable,
        funds: &Funds<L>,
        exclude: Bitboard<L::Slot>,
        paying: Paying<L>,
        objects: Bitboard<L::Slot>,
        kinds: &dyn Fn(L::Slot) -> u8,
    ) -> bool {
        if !self.differs() {
            return funds.pays_with_objects(s, t, self.cost, exclude, paying, objects, kinds);
        }
        if self.spends.hides_only_colors() || self.restricted_x.is_active() {
            return self.pays_apart(s, t, funds, exclude, paying, objects, kinds);
        }
        // Any mana pays what is left, so only how many objects pay matters. Those that make no
        // mana are the first to pay.
        let sources = (funds.sources_for(s, t, paying)).unwrap_or(Bitboard::EMPTY);
        let sources = sources & !exclude;
        let payers = mana::payers(self.cost, [objects & !sources, objects & sources], kinds);
        let by_mana = self.by_mana(s, t, funds.player(), || paying);
        funds.pays_with_objects(s, t, by_mana, exclude, paying, payers, &|_| 0)
    }

    /// [`Funds::pays_with_outlets_and_objects`] for this cost. It says no where mana may pay
    /// symbols that objects can't, so that the answer may say no to a cost a payment could make.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn pays_with_outlets(
        self,
        s: &State<L>,
        t: &GameTable,
        funds: &Funds<L>,
        exclude: Bitboard<L::Slot>,
        paying: Paying<L>,
        objects: Bitboard<L::Slot>,
        kinds: &dyn Fn(&State<L>, L::Slot) -> u8,
    ) -> Result<bool, Full> {
        Ok(!self.differs()
            && funds
                .pays_with_outlets_and_objects(s, t, self.cost, exclude, paying, objects, kinds)?)
    }

    /// [`ForObjects::pays_with_objects`] where mana of one color alone pays the colored symbols, or pays
    /// those of another color too, and
    /// an object still pays only symbols of its own colors: "you may tap an untapped creature of
    /// that color you control rather than pay that mana" (see CR 702.51a). So the objects pay some
    /// of the colored symbols as printed, each number of them is tried, and the rest is a cost that
    /// mana pays and that the other objects pay only the generic part of.
    #[cold]
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn pays_apart(
        self,
        s: &State<L>,
        t: &GameTable,
        funds: &Funds<L>,
        exclude: Bitboard<L::Slot>,
        paying: Paying<L>,
        objects: Bitboard<L::Slot>,
        kinds: &dyn Fn(L::Slot) -> u8,
    ) -> bool {
        let sources = (funds.sources_for(s, t, paying)).unwrap_or(Bitboard::EMPTY);
        // The costs left once objects paid some symbols, with the objects that did.
        let mut left = vec![(self.cost, Bitboard::EMPTY)];
        let mut next = 0;
        while let Some(&(cost, paid)) = left.get(next) {
            next += 1;
            let rest = objects & !paid;
            let rest_cost = self.left(cost);
            if rest_cost.restricted_x.is_active() {
                let free = rest & (!sources | exclude | paid);
                let free_count = s
                    .each_token(free)
                    .fold(0u64, |n, _, count| n.saturating_add(count));
                let used = free_count.min(rest_cost.cost.generic.to_u64());
                let after_free = rest_cost.after_generic_objects(used);
                let dorks = rest & !free;
                if after_free.pays_with_dorks_for_x(
                    s,
                    t,
                    funds,
                    exclude | paid,
                    paying,
                    dorks,
                    u8::MAX,
                    &|way, ex, dorks, _| {
                        funds.pays_with_objects(s, t, way, ex, paying, dorks, &|_| 0)
                    },
                ) {
                    return true;
                }
            } else {
                let ways = rest_cost.ways_by_mana(s, t, funds.player(), paying);
                if ways.into_iter().any(|way| {
                    funds.pays_with_objects(s, t, way, exclude | paid, paying, rest, &|_| 0)
                }) {
                    return true;
                }
            }
            for color in 0..crate::mana::KINDS - 1 {
                // One of each sort of object: those that make no mana differ only in the symbols they
                // pay, and those that do, in what they are too.
                let mut sorts = Vec::new();
                for object in rest.one_per_stack().sorted(|slot| slot) {
                    let paying = kinds(object);
                    let sort = (
                        paying,
                        sources.contains(object).then(|| s.definition(object)),
                    );
                    if paying & (1 << color) == 0 || sorts.contains(&sort) {
                        continue;
                    }
                    sorts.push(sort);
                    for fewer in symbols_of(cost, color) {
                        let route = (fewer, paid | Bitboard::single(object));
                        // The same symbols may be paid in another order.
                        if !left.contains(&route) {
                            left.push(route);
                        }
                    }
                }
            }
        }
        false
    }

    /// [`payable_with_substitutes`] for this cost.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn pays_with_substitutes(
        self,
        s: &State<L>,
        t: &GameTable,
        funds: &Funds<L>,
        most: u8,
        objects: Bitboard<L::Slot>,
        exclude: Bitboard<L::Slot>,
        paying: Paying<L>,
    ) -> bool {
        if self.restricted_x.is_active() {
            return self
                .pays_restricted_with_substitutes(s, t, funds, most, objects, exclude, paying);
        }
        let most = if self.differs() {
            most.min(u8::try_from(self.cost.generic.to_u64()).unwrap_or(u8::MAX))
        } else {
            most
        };
        if let Spends::ColorAs { .. } = self.spends {
            return (self.ways_by_mana(s, t, funds.player(), paying).into_iter()).any(|cost| {
                payable_with_substitutes(s, t, funds, cost, most, objects, exclude, paying)
            });
        }
        let cost = self.by_mana(s, t, funds.player(), || paying);
        payable_with_substitutes(s, t, funds, cost, most, objects, exclude, paying)
    }

    /// `self` after `paid` generic mana have been paid by objects (which pay the restricted part
    /// of {X} first).
    fn after_generic_objects(self, paid: u64) -> Self {
        let generic = self.cost.generic.to_u64().saturating_sub(paid);
        let cost = self
            .cost
            .map_generic(|_| L::Mana::try_from_u64(generic).expect("smaller than generic"));
        ForObjects {
            cost,
            restricted_x: self.restricted_x.after_paying_generic(paid),
            ..self
        }
    }

    /// [`ForObjects::pays_with_substitutes`] where mana alone is restricted on {X}
    /// ([`RestrictedX`]), while objects pay {X} as generic mana.
    #[cold]
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn pays_restricted_with_substitutes(
        self,
        s: &State<L>,
        t: &GameTable,
        funds: &Funds<L>,
        most: u8,
        objects: Bitboard<L::Slot>,
        exclude: Bitboard<L::Slot>,
        paying: Paying<L>,
    ) -> bool {
        let Ok(sources) = funds.sources_for(s, t, paying) else {
            return mana::assumed_payable();
        };
        let free = objects & (!sources | exclude);
        let free_count = s
            .each_token(free)
            .fold(0u64, |n, _, count| n.saturating_add(count));
        let used = free_count
            .min(u64::from(most))
            .min(self.cost.generic.to_u64());
        let after_free = self.after_generic_objects(used);
        let most = most - u8::try_from(used).expect("at most most");
        let dorks = objects & !free;
        after_free.pays_with_dorks_for_x(
            s,
            t,
            funds,
            exclude,
            paying,
            dorks,
            most,
            &|way, ex, rest, left| {
                payable_with_substitutes(s, t, funds, way, left, rest, ex, paying)
            },
        )
    }

    /// Whether `funds` and `dorks` (objects that also make mana) can pay `self` when `dorks` pay
    /// only generic mana (up to `most` of them). Any of `dorks` tapped for the restricted part of
    /// {X} leaves a smaller `restricted_x` for mana.
    #[cold]
    #[inline(never)]
    #[allow(clippy::too_many_arguments, clippy::type_complexity)]
    fn pays_with_dorks_for_x(
        self,
        s: &State<L>,
        t: &GameTable,
        funds: &Funds<L>,
        exclude: Bitboard<L::Slot>,
        paying: Paying<L>,
        dorks: Bitboard<L::Slot>,
        most: u8,
        pays: &dyn Fn(PaymentCost<L>, Bitboard<L::Slot>, Bitboard<L::Slot>, u8) -> bool,
    ) -> bool {
        const BOTH_WAYS: usize = 6;
        let needed = self.restricted_x.needed().min(u64::from(most));
        if needed == 0 || dorks.is_empty() {
            return self
                .ways_by_mana(s, t, funds.player(), paying)
                .into_iter()
                .any(|way| pays(way, exclude, dorks, most));
        }
        // Try subsets of mana-making objects paying the restricted part of {X}.
        let (list, len) = dorks.one_per_stack().fold(
            ([L::Slot::default(); BOTH_WAYS], 0usize),
            |(mut list, len), slot| {
                if len < BOTH_WAYS {
                    list[len] = slot;
                    (list, len + 1)
                } else {
                    (list, len)
                }
            },
        );
        let list = &list[..len];
        (0u32..1 << len).any(|mask| {
            let k = u64::from(mask.count_ones());
            if k > needed {
                return false;
            }
            let mut tapped = Bitboard::EMPTY;
            for (i, &slot) in list.iter().enumerate() {
                if mask & (1 << i) != 0 {
                    tapped.insert(slot);
                }
            }
            let after = self.after_generic_objects(k);
            let left = most.saturating_sub(u8::try_from(k).expect("at most BOTH_WAYS"));
            after
                .ways_by_mana(s, t, funds.player(), paying)
                .into_iter()
                .any(|way| pays(way, exclude | tapped, dorks & !tapped, left))
        })
    }
}

/// `cost` less one symbol that mana of the color at `color` pays as printed: one of that color, or
/// a hybrid one with a half of it, for each pair it has.
fn symbols_of<N: Copy, S: SymbolCount>(
    cost: ManaCost<N, S>,
    color: usize,
) -> impl Iterator<Item = ManaCost<N, S>> {
    let single = (cost.symbols[color] != S::NO_SYMBOLS).then(|| {
        let mut fewer = cost;
        fewer.symbols[color] -= S::from(1);
        fewer
    });
    let pairs = (cost.hybrid.pairs())
        .filter(move |&(pair, _)| pair & (1 << color) != 0)
        .map(move |(pair, _)| ManaCost {
            hybrid: cost.hybrid.without_one(pair),
            ..cost
        });
    single.into_iter().chain(pairs)
}
