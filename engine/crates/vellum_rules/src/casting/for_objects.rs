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

use vellum_card::mana::{HybridCounts as _, SymbolCount};
use vellum_kernel::layout::PaymentCost;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::any_mana::Spends;
use super::costs::total_by_symbol;
use super::parts::payable_with_substitutes;
use crate::bitboard::Bitboard;
use crate::card::ManaCost;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::mana::{self, Funds, Paying};
use crate::state::{Casting, StackEntry, State};
use crate::table::GameTable;

/// What is left to pay of a cost, by its own symbols, and the mana that may be spent on them.
#[derive(Clone, Copy)]
pub(super) struct ForObjects<L: Layout> {
    /// The cost as objects pay it.
    pub(super) cost: PaymentCost<L>,
    /// One that hides no symbols where mana pays the same symbols as objects do.
    spends: Spends,
}

impl<L: Layout> ForObjects<L> {
    /// A cost whose symbols mana pays as they say.
    pub(super) fn as_printed(cost: PaymentCost<L>) -> Self {
        ForObjects {
            cost,
            spends: Spends::AsPrinted,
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
            ForObjects { cost, spends }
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
        if !spends.hides_symbols() || !chosen {
            return Ok(ForObjects::as_printed(cost));
        }
        let symbols = match symbols {
            Some(symbols) => symbols,
            None => total_by_symbol(s, t, entry, c, 0)?,
        }
        .paying_life(0);
        let generic = (cost.generic.to_u64()).saturating_sub(spends.hidden(symbols));
        let generic = L::Mana::try_from_u64(generic).ok_or(Full::here())?;
        let symbols = symbols.map_generic(|_| generic);
        Ok(ForObjects::of(s, t, c.player, symbols, spends))
    }

    /// The same payment with `cost` left to pay, by its own symbols.
    pub(super) fn left(self, cost: PaymentCost<L>) -> Self {
        ForObjects { cost, ..self }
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
        if self.spends == Spends::AsPrinted {
            return self.cost;
        }
        // A cost too large for the layout as generic mana is too large to pay in it.
        (self.spends.on_payment(s, t, player, self.cost, paying)).unwrap_or(self.cost)
    }

    /// The costs that mana can pay what is left as, any of which will do.
    fn ways_by_mana(
        self,
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        paying: Paying<L>,
    ) -> Vec<PaymentCost<L>> {
        if let Spends::ColorAs { from, to } = self.spends {
            self.cost.ways_with_color_as(from, to).collect()
        } else {
            vec![self.by_mana(s, t, player, || paying)]
        }
    }

    /// Whether mana may pay symbols that objects can't.
    pub(super) fn differs(self) -> bool {
        self.spends.hides_symbols()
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
        if self.spends.hides_only_colors() {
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
            let ways = self.left(cost).ways_by_mana(s, t, funds.player(), paying);
            if ways
                .into_iter()
                .any(|way| funds.pays_with_objects(s, t, way, exclude | paid, paying, rest, &|_| 0))
            {
                return true;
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
