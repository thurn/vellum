//! The increases, reductions and minimum of a spell's total cost, added up and then applied
//! together.
//!
//! Implements: CR 118.7b, CR 118.7c, CR 118.7d

use crate::table::GameTable;
use vellum_card::mana::{HybridCounts as _, SymbolCount};
use vellum_card::{CastingOption, Castings, Face, ManaCost, Players, SpellCost, Types, Zone};

use crate::bitboard::Bitboard;
use crate::filter;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::state::{State, Target};
use vellum_kernel::state::ZoneKey;

/// What the rule changes found so far do to the total cost of one spell.
#[derive(Clone, Copy, Default)]
pub(super) struct CostChanges {
    /// The generic mana of the increases.
    pub(super) more: u64,
    /// The generic mana of the reductions.
    pub(super) less: u64,
    /// The mana of the reductions with symbols ([`SpellCost::LessMana`]): a count of
    /// [`SYMBOL_BITS`] for each [`vellum_card::ManaColor`] index. One number, so that a game
    /// with no such reduction only tests it for zero.
    less_symbols: u128,
    /// The colored mana of the reductions that reduce no other ([`SpellCost::LessColoredMana`]),
    /// counted as `less_symbols` is.
    less_colored: u128,
    /// The generic mana that reductions of buyback costs may take off one
    /// ([`SpellCost::LessForBuyback`]), before [`Self::settle_buyback`] counts what they do take.
    pub(super) less_buyback: u32,
    /// The colored mana of the increases ([`SpellCost::MoreColoredMana`]), counted as
    /// `less_symbols` is.
    more_colored: u128,
    /// The greatest minimum.
    floor: u8,
}

/// What the caster's own choices take off a spell's total cost, beside what the rule changes do.
#[derive(Clone, Copy)]
pub(crate) struct Less {
    pub(crate) generic: u64,
    /// The mana cost of a permanent sacrificed for the spell (see CR 702.48a), whose colored and
    /// colorless symbols reduce mana of their own type.
    pub(crate) mana: Option<ManaCost>,
}

impl Less {
    pub(crate) const NONE: Less = Less::generic(0);

    pub(crate) const fn generic(generic: u64) -> Less {
        Less {
            generic,
            mana: None,
        }
    }

    /// This and `generic` more generic mana.
    #[must_use]
    pub(crate) const fn and(self, generic: u64) -> Less {
        Less {
            generic: self.generic.saturating_add(generic),
            ..self
        }
    }

    /// This and `symbols`, which are colored ones alone.
    #[must_use]
    pub(crate) fn and_symbols(self, symbols: ManaCost) -> Less {
        Less {
            mana: Some(self.mana.map_or(symbols, |mana| mana.plus(symbols))),
            ..self
        }
    }

    /// This and `other`, what two objects take off together. One of them at most is a mana cost.
    #[must_use]
    pub(crate) fn beside(self, other: Less) -> Less {
        debug_assert!(self.mana.is_none() || other.mana.is_none());
        Less {
            generic: self.generic.saturating_add(other.generic),
            mana: self.mana.or(other.mana),
        }
    }
}

/// The bits of one count of [`CostChanges::less_symbols`].
const SYMBOL_BITS: usize = 20;

/// The most a count holds: more symbols than the total cost of any spell has, so a count that
/// stops there takes them all.
const MOST_SYMBOLS: u128 = (1 << SYMBOL_BITS) - 1;

/// The caster chooses the alternative cost before cost reductions apply (see [CR 601.2f]):
/// "The total cost is the mana cost or alternative cost (as determined in rule 601.2b), plus
/// all additional costs and cost increases, and minus all cost reductions."
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
pub(super) fn for_cast(change: SpellCost, t: &GameTable, face: &Face, costs: Castings) -> bool {
    if let SpellCost::LessForKind(kind, _)
    | SpellCost::MoreForKind(kind, _)
    | SpellCost::LessByForKind(kind, _) = change
    {
        costs.kinds(face, t.keyed_grants()).contains(kind)
    } else {
        true
    }
}

impl CostChanges {
    /// Whether they leave every cost as it is.
    #[inline]
    pub(super) fn is_none(&self) -> bool {
        (self.more | self.less | u64::from(self.floor)) == 0
            && (self.less_symbols | self.less_colored | self.more_colored) == 0
            && self.less_buyback == 0
    }

    /// Counts the reductions of buyback costs among the others, up to the generic mana of the buyback
    /// cost that the caster pays (see [CR 601.2f]): "If the mana component of the total cost is
    /// reduced to nothing by cost reduction effects, it is considered to be {0}. It can't be reduced
    /// to less than {0}." So they leave the spell's own generic mana as it is.
    ///
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    #[inline]
    pub(super) fn settle_buyback(&mut self, t: &GameTable, face: &Face, costs: Castings) {
        if self.less_buyback != 0 {
            self.take_buyback(t, face, costs);
        }
    }

    #[cold]
    #[inline(never)]
    fn take_buyback(&mut self, t: &GameTable, face: &Face, costs: Castings) {
        let less = u64::from(std::mem::take(&mut self.less_buyback));
        let generic: u64 = (costs.paid(face, t.keyed_grants()))
            .filter_map(|option| {
                if let CastingOption::Buyback(cost) | CastingOption::BuybackParts { cost, .. } =
                    option
                {
                    Some(u64::from(cost.generic))
                } else {
                    None
                }
            })
            .sum();
        self.less += less.min(generic);
    }

    /// Adds a change. `by` is the evaluated dynamic amount, found by the caller.
    #[inline]
    pub(super) fn add(&mut self, change: SpellCost, by: u32) {
        // At most one byte per rule per permanent, of which the slot pool has at most 512, and
        // a count of at most `u32::MAX` for each.
        match change {
            SpellCost::More(n) | SpellCost::MoreForKind(_, n) => self.more += u64::from(n),
            // `by` is what is added now, none on the caster's own turn.
            SpellCost::MoreBy(_) | SpellCost::MoreOffTurn(_) => self.more += u64::from(by),
            SpellCost::Less(n)
            | SpellCost::LessForKind(_, n)
            | SpellCost::LessIfTargetController { amount: n, .. } => {
                self.less += u64::from(n);
            }
            SpellCost::LessForBuyback(n) => self.less_buyback += u32::from(n),
            SpellCost::LessBy(_)
            | SpellCost::LessByForKind(..)
            | SpellCost::LessByItsOwn(_)
            | SpellCost::NextLessBy(_)
            | SpellCost::NextUndaunted
            | SpellCost::NextAffinity(_)
            | SpellCost::LessPerSharedCardType(_)
            | SpellCost::LessPerChosenColor
            | SpellCost::LessPerSameNameInGraveyard { .. } => self.less += u64::from(by),
            SpellCost::LessMana(mana) => self.add_mana(mana, 1),
            SpellCost::LessColoredMana(mana) => add_symbols(&mut self.less_colored, mana, 1),
            SpellCost::MoreColoredMana(mana) => add_symbols(&mut self.more_colored, mana, 1),
            SpellCost::LessManaForEach((mana, _)) => self.add_mana(mana, by),
            SpellCost::AtLeast(n) => self.floor = self.floor.max(n),
            // Strive's colored increase is added with the spell's other costs, before the rule
            // changes (`casting::strive`), so it counts 0 here.
            // Life is no part of the mana ([`super::Raise::life`]).
            // Nor are the permanents of a part added for each symbol (`casting::added_part`).
            SpellCost::PerExtraTarget(_)
            | SpellCost::Life(_)
            | SpellCost::LifePerTarget(_)
            | SpellCost::PartPerSymbol(..) => {}
            // `by` is the number of targets (or creature targets).
            SpellCost::LessPerTarget(n) | SpellCost::LessPerCreatureTarget(n) => {
                self.less += u64::from(n) * u64::from(by);
            }
            SpellCost::MorePerTarget(n) => self.more += u64::from(n) * u64::from(by),
        }
    }

    /// Adds a reduction by `mana`, `times` times.
    #[cold]
    #[inline(never)]
    fn add_mana(&mut self, mana: &ManaCost, times: u32) {
        self.less += u64::from(mana.generic) * u64::from(times);
        add_symbols(&mut self.less_symbols, mana, times);
    }

    /// All the mana of the reductions, whatever its type.
    pub(super) fn less_in_all(&self) -> u64 {
        let symbols = [self.less_symbols, self.less_colored];
        self.less + symbols.into_iter().flat_map(counts).sum::<u64>()
    }

    /// The greatest minimum of the total cost.
    pub(super) fn least(&self) -> u64 {
        self.floor.into()
    }

    /// `cost` with the changes made, and with `less` taken off too, if anything. The halves of the
    /// hybrid symbols in `less` are chosen for the cost as the increases leave it (see CR 118.7e).
    pub(super) fn apply_with<S: SymbolCount>(
        mut self,
        mut cost: ManaCost<u64, S>,
        less: Option<&Less>,
    ) -> ManaCost<u64, S> {
        if let Some(less) = less {
            self.less = self.less.saturating_add(less.generic);
            if let Some(mana) = &less.mana {
                if self.more_colored != 0 {
                    raise_symbols(&mut cost, counts(self.more_colored));
                    self.more_colored = 0;
                }
                self.add_mana(&mana.halves_reducing(&cost), 1);
            }
        }
        self.apply(cost)
    }

    /// `cost` with the changes made.
    #[inline]
    pub(super) fn apply<S: SymbolCount>(&self, mut cost: ManaCost<u64, S>) -> ManaCost<u64, S> {
        // Every increase comes before the reductions (see CR 601.2f).
        if self.more_colored != 0 {
            raise_symbols(&mut cost, counts(self.more_colored));
        }
        let mut less = self.less;
        // The caster may apply reductions in any order (see CR 601.2f). The one that reduces
        // colored mana alone comes first, since any other can still reduce generic mana.
        if self.less_colored != 0 {
            take_symbols(&mut cost, counts(self.less_colored));
        }
        if self.less_symbols != 0 {
            less += take_symbols(&mut cost, counts(self.less_symbols));
        }
        // Generic cost floors at zero. The minimum applies after all increases and reductions.
        let floor = u64::from(self.floor).saturating_sub(cost.payment_symbols());
        let generic = cost.generic + self.more;
        cost.generic = generic.saturating_sub(less).max(floor);
        if cost.hybrid.has_monocolored() {
            return crate::mana::reduced_cost(cost, generic, less, self.floor.into());
        }
        cost
    }
}

/// Adds the symbols of `mana`, `times` times, to the counts in `sum`
/// ([`CostChanges::less_symbols`]).
#[cold]
#[inline(never)]
fn add_symbols(sum: &mut u128, mana: &ManaCost, times: u32) {
    for (color, n) in mana.symbols.into_iter().enumerate() {
        let shift = color * SYMBOL_BITS;
        let count = (*sum >> shift) & MOST_SYMBOLS;
        let room = MOST_SYMBOLS - count;
        let more = u128::from(n) * u128::from(times);
        *sum += more.min(room) << shift;
    }
}

/// The counts in `sum` ([`CostChanges::less_symbols`]), by [`vellum_card::ManaColor`] index.
fn counts(sum: u128) -> [u64; 6] {
    core::array::from_fn(|color| ((sum >> (color * SYMBOL_BITS)) & MOST_SYMBOLS) as u64)
}

/// Adds the colored symbols `more` to `cost`. Its Phyrexian symbols stay of the color they were, and
/// the added ones are not Phyrexian.
#[cold]
#[inline(never)]
fn raise_symbols<S: SymbolCount>(cost: &mut ManaCost<u64, S>, more: [u64; 6]) {
    if let Some(phyrexian) = cost.phyrexian_color()
        && (more.iter().enumerate()).any(|(color, &n)| n > 0 && color != phyrexian)
    {
        let named = u8::try_from(phyrexian).ok();
        cost.hybrid = cost.hybrid.naming_phyrexian_color(named);
    }
    for (symbols, n) in cost.symbols.iter_mut().zip(more) {
        if let Ok(sum) = S::try_from((*symbols).into().saturating_add(n)) {
            *symbols = sum;
        } else {
            // More symbols than the cost can hold: as much mana, though of any type.
            cost.generic = cost.generic.saturating_add(n);
        }
    }
}

/// Takes the symbols `left` from the symbols of `cost`, and returns how many are left over to
/// reduce its generic mana ([CR 118.7c]): "If a cost is reduced by an amount of colored mana
/// that exceeds its mana component of that color, the cost's mana component of that color is
/// reduced to nothing and the cost's generic mana component is reduced by the difference." With
/// none of that color in the cost, the whole amount is left over ([CR 118.7b]): "If a cost is
/// reduced by an amount of colored or colorless mana, but the cost doesn't require mana of that
/// type, the cost is reduced by that amount of generic mana." Colorless mana is the same
/// ([CR 118.7d]): "If a cost is reduced by an amount of colorless mana that exceeds its colorless
/// mana component, the cost's colorless mana component is reduced to nothing and the cost's
/// generic mana component is reduced by the difference."
///
/// A hybrid symbol is reduced as whichever half the caster would announce (see CR 601.2b), so
/// a color left over takes a hybrid symbol with that half before any generic mana, which
/// leaves the caster the cost that is easiest to pay. So is a monocolored one, such as {2/W}.
///
/// [CR 118.7b]: https://yawgatog.com/resources/magic-rules/#R1187b
/// [CR 118.7c]: https://yawgatog.com/resources/magic-rules/#R1187c
/// [CR 118.7d]: https://yawgatog.com/resources/magic-rules/#R1187d
#[cold]
#[inline(never)]
fn take_symbols<S: SymbolCount>(cost: &mut ManaCost<u64, S>, mut left: [u64; 6]) -> u64 {
    let phyrexian = cost.phyrexian_color();
    for (symbols, left) in cost.symbols.iter_mut().zip(&mut left) {
        let taken = (*left).min((*symbols).into());
        *symbols -= S::try_from(taken).unwrap_or(S::NO_SYMBOLS);
        *left -= taken;
    }
    // A Phyrexian symbol is also one of its color's symbols, so no more are left than those.
    *cost = cost.with_phyrexian_among(phyrexian);
    while let Some((color, pair)) = next_hybrid(cost, &left) {
        cost.hybrid = cost.hybrid.without_one(pair);
        left[color] -= 1;
    }
    // A {C} left over takes a symbol such as {C/W}, as its colorless half.
    while left[5] > 0
        && cost.hybrid.has_colorless_hybrid()
        && let Some(fewer) = (0..5).find_map(|color| cost.paying_half_with_colorless(color))
    {
        *cost = fewer;
        left[5] -= 1;
    }
    if cost.hybrid.has_monocolored() {
        let mut symbols = cost.hybrid.monocolored();
        for (color, left) in left.iter_mut().enumerate().take(5) {
            while *left > 0
                && let Some((fewer, generic)) = symbols.without_one(color)
            {
                symbols = fewer;
                cost.generic += u64::from(generic);
                *left -= 1;
            }
        }
        cost.hybrid = cost.hybrid.with_monocolored(symbols);
    }
    left.iter().sum()
}

/// The next hybrid symbol to reduce, and the color that reduces it: the color left over that the
/// fewest hybrid symbols have as a half goes first, so that it isn't left with none.
fn next_hybrid<S: SymbolCount>(cost: &ManaCost<u64, S>, left: &[u64; 6]) -> Option<(usize, u8)> {
    let halves = |color: usize| {
        let with_it = move |&(pair, _): &(u8, u64)| pair & (1 << color) != 0;
        cost.hybrid.pairs().filter(with_it)
    };
    let color = (0..5)
        .filter(|&color| left[color] > 0 && halves(color).next().is_some())
        .min_by_key(|&color| halves(color).map(|(_, n)| n).sum::<u64>())?;
    // Of its symbols, one whose other half has no color left over to reduce it, if any.
    halves(color)
        .map(|(pair, _)| pair)
        .min_by_key(|pair| {
            (0..5).any(|other| other != color && pair & (1 << other) != 0 && left[other] > 0)
        })
        .map(|pair| (color, pair))
}

/// Whether `target` is a creature permanent on the battlefield (see [CR 109.2]): "If a spell or
/// ability uses a description of an object that includes a card type or subtype, but doesn't refer
/// to a specific zone or include the word 'card,' 'spell,' 'source,' or 'scheme,' it means a
/// permanent of that card type or subtype on the battlefield." Players, spells on the stack,
/// abilities, and creature cards in other zones don't count.
///
/// [CR 109.2]: https://yawgatog.com/resources/magic-rules/#R1092
#[inline]
pub(super) fn is_creature_target<L: Layout>(s: &State<L>, target: Target<L>) -> bool {
    target.as_object().is_some_and(|obj| {
        s.is_current(obj)
            && s.object(obj.slot).zone() == Zone::Battlefield
            && s.derived(obj.slot).types.contains(Types::CREATURE)
    })
}

/// How many different objects and players `targets` name, each counted once however many
/// instances of "target" name it. One instance names like tokens of one stack as one place more
/// than once, and those are different tokens.
#[cold]
#[inline(never)]
pub(super) fn different_targets<L: Layout>(targets: &[Target<L>]) -> u32 {
    count_distinct(targets, None)
}

/// How many different creature permanents on the battlefield `targets` name, each counted once
/// however many instances of "target" name it (see [CR 109.2]).
///
/// [CR 109.2]: https://yawgatog.com/resources/magic-rules/#R1092
#[cold]
#[inline(never)]
pub(super) fn different_creature_targets<L: Layout>(s: &State<L>, targets: &[Target<L>]) -> u32 {
    count_distinct(targets, Some(s))
}

/// The cards in the graveyards of `whose`, read with `controller` as "you", that share a name with
/// the spell that the card in `spell` is cast as with `face` (see [CR 201.2a]): "Two or more
/// objects have the same name if they have at least one name in common". The spell's own card is
/// not counted: it is on the stack as its cost is determined (see CR 601.2a).
///
/// [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a
#[cold]
#[inline(never)]
pub(super) fn same_named_in_graveyards<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spell: L::Slot,
    face: &Face,
    controller: Seat,
    whose: Players,
) -> u32 {
    let mut cards = Bitboard::<L::Slot>::EMPTY;
    for player in s.players().in_seat_order() {
        if filter::is_for(&whose, player, controller) {
            cards |= s.zone(ZoneKey::Of(player, Zone::Graveyard));
        }
    }
    cards.remove(spell);
    let spell = s.copiable(spell);
    let shares = |card: L::Slot| {
        (s.names_of(t, card).own()).any(|name| spell.has_name_as_spell(t, face, name))
    };
    cards.filter(shares).count()
}

/// Distinct targets in `targets`, restricted to creature permanents when `creatures_in` is `Some`.
fn count_distinct<L: Layout>(targets: &[Target<L>], creatures_in: Option<&State<L>>) -> u32 {
    // Which of its instance's choices of that place the target at `i` is.
    let nth = |i: usize| {
        let same = |earlier: &&Target<L>| {
            earlier.same_choice(targets[i]) && earlier.spec() == targets[i].spec()
        };
        targets[..i].iter().filter(same).count()
    };
    let first = |&i: &usize| {
        creatures_in.is_none_or(|s| is_creature_target(s, targets[i]))
            && !(0..i).any(|j| targets[j].same_choice(targets[i]) && nth(j) == nth(i))
    };
    u32::try_from((0..targets.len()).filter(first).count()).unwrap_or(u32::MAX)
}

/// How many targets of `targets` a per-target `change` counts.
#[inline]
pub(super) fn counted_targets<L: Layout>(
    s: &State<L>,
    targets: &[Target<L>],
    change: SpellCost,
) -> u32 {
    if matches!(change, SpellCost::LessPerCreatureTarget(_)) {
        different_creature_targets(s, targets)
    } else {
        different_targets(targets)
    }
}

/// The targets chosen so far for `spell`, if it is on the stack being cast or cast: none
/// before it is (see [CR 601.2c]): "The player announces their choice of an appropriate object
/// or player for each target the spell requires."
///
/// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
pub(super) fn chosen<L: Layout>(s: &State<L>, spell: L::Slot) -> &[Target<L>] {
    s.spell(s.object_ref(spell))
        .and_then(|spell| s.spell_entry(spell))
        .map_or(&[], |entry| Queue::as_slice(&entry.targets))
}

#[cfg(test)]
mod tests {
    use vellum_card::mana;

    use super::*;

    /// `cost` reduced by `less`, both in mana notation.
    fn reduced(cost: &str, less: &'static ManaCost) -> ManaCost<u64> {
        let mut changes = CostChanges::default();
        changes.add(SpellCost::LessMana(less), 0);
        changes.apply(mana(cost).map_generic(u64::from))
    }

    static FIVE: ManaCost = mana("{W}{U}{B}{R}{G}");

    #[test]
    fn a_reduction_of_each_color_respects_the_chosen_hybrid_halves() {
        let mut changes = CostChanges::default();
        changes.add(SpellCost::LessColoredMana(&FIVE), 0);
        for (cost, left) in [
            ("{4}{R}{W}{W}", "{4}{W}"),
            ("{2}{W/U}{W/U}", "{2}"),
            ("{2}{W/U}{W/U}{W/U}", "{2}{W/U}"),
            ("{0}", "{0}"),
        ] {
            assert_eq!(
                changes.apply(mana(cost).map_generic(u64::from)),
                mana(left).map_generic(u64::from),
                "{cost}"
            );
        }
        changes.add(SpellCost::LessColoredMana(&FIVE), 0);
        assert_eq!(
            changes.apply(mana("{4}{R}{W}{W}").map_generic(u64::from)),
            mana("{4}").map_generic(u64::from)
        );
    }

    #[test]
    fn a_color_reduces_its_symbols_and_the_rest_reduces_generic_mana() {
        for (cost, left) in [
            ("{4}{W}", "{0}"),
            ("{3}{W}{W}", "{W}"),
            ("{U}{U}{U}", "{U}{U}"),
            ("{7}", "{2}"),
            ("{6}{C}", "{1}{C}"),
        ] {
            let left = mana(left).map_generic(u64::from);
            assert_eq!(reduced(cost, &FIVE), left, "{cost}");
        }
    }

    #[test]
    fn a_color_left_over_reduces_a_hybrid_symbol_before_generic_mana() {
        for (cost, left) in [
            ("{4}{W/U}{W/U}", "{1}"),
            ("{W/U}{W/U}{W/U}", "{W/U}"),
            ("{2}{W}{W/U}{U/B}", "{0}"),
            ("{W/U}{U/B}{W/B}", "{0}"),
        ] {
            let left = mana(left).map_generic(u64::from);
            assert_eq!(reduced(cost, &FIVE), left, "{cost}");
        }
    }

    /// Eluge's ruling: "if you control four lands with flood counters on them and you cast Season
    /// of Weaving (a sorcery with mana cost {4}{U}{U}) ... its total cost will be {2}."
    #[test]
    fn a_reduction_for_each_takes_the_symbols_first() {
        static EACH: (ManaCost, vellum_card::Amount) = (mana("{U}"), vellum_card::Amount::X);
        for (cost, times, left) in [
            ("{4}{U}{U}", 4, "{2}"),
            ("{4}{U}{U}", 1, "{4}{U}"),
            ("{3}{R}", 2, "{1}{R}"),
            ("{1}{U}", 0, "{1}{U}"),
            ("{1}{U}", u32::MAX, "{0}"),
        ] {
            let mut changes = CostChanges::default();
            let each = SpellCost::LessManaForEach(&EACH);
            changes.add(each, times);
            changes.add(each, 0);
            let left = mana(left).map_generic(u64::from);
            assert_eq!(
                changes.apply(mana(cost).map_generic(u64::from)),
                left,
                "{cost}"
            );
        }
    }

    /// One less mana lowers only a symbol paid as {2}: {2/W}{2/W} is {1}{W} or {3}, and never
    /// {W}{W} for less. A color takes away a whole symbol of that color.
    #[test]
    fn a_monocolored_symbol_is_reduced_as_either_half() {
        static ONE: ManaCost = mana("{1}");
        static WHITE: ManaCost = mana("{W}");
        let less = reduced("{2/W}{2/W}", &ONE);
        assert_eq!((less.total(0), less.generic), (2, 0));
        assert_eq!(less.hybrid.monocolored().as_generic(), 3);
        assert_eq!(
            reduced("{1}{2/W}{2/W}", &ONE),
            mana("{2/W}{2/W}").map_generic(u64::from)
        );
        assert_eq!(
            reduced("{2/W}{2/U}", &WHITE),
            mana("{2/U}").map_generic(u64::from)
        );
    }

    #[test]
    fn a_phyrexian_symbol_is_reduced_as_its_color() {
        static WHITE: ManaCost = mana("{W}");
        static BLACK: ManaCost = mana("{B}");
        assert_eq!(reduced("{B/P}", &FIVE).total(0), 0);
        assert_eq!(reduced("{B/P}", &FIVE).phyrexian(), 0);
        assert_eq!(reduced("{1}{B/P}{B/P}", &FIVE).phyrexian(), 1);
        let omnath = "{W}{U}{B/P}{R}{G}";
        let left = |notation| mana(notation).map_generic(u64::from);
        assert_eq!(reduced(omnath, &WHITE), left("{U}{B/P}{R}{G}"));
        assert_eq!(reduced(omnath, &BLACK), left("{W}{U}{R}{G}"));
        assert_eq!(reduced(omnath, &FIVE), left("{0}"));
    }

    /// Bard Class's ruling: "a spell that costs {2}{G} to cast would instead cost {2} to cast."
    #[test]
    fn a_reduction_of_colored_mana_alone_leaves_generic_mana() {
        static RED_GREEN: ManaCost = mana("{R}{G}");
        for (cost, times, left) in [
            ("{2}{G}", 1, "{2}"),
            ("{2}{R}{G}", 1, "{2}"),
            ("{2}{R}{R}{G}", 1, "{2}{R}"),
            ("{2}{R}{R}{G}", 2, "{2}"),
            ("{4}", 1, "{4}"),
            ("{1}{W}{C}", 1, "{1}{W}{C}"),
            ("{1}{R/W}{G/U}", 1, "{1}"),
            ("{1}{R/G}", 1, "{1}"),
            ("{2}{R/P}{W}", 1, "{2}{W}"),
            ("{1}{2/R}{2/W}", 1, "{1}{2/W}"),
        ] {
            let mut changes = CostChanges::default();
            for _ in 0..times {
                changes.add(SpellCost::LessColoredMana(&RED_GREEN), 0);
            }
            assert!(!changes.is_none());
            assert_eq!(
                changes.apply(mana(cost).map_generic(u64::from)),
                mana(left).map_generic(u64::from),
                "{cost}"
            );
        }
    }

    /// Beside a reduction whose symbols reduce generic mana too, the one of colored mana alone
    /// takes the symbol, which leaves the least to pay.
    #[test]
    fn a_reduction_of_colored_mana_alone_comes_before_the_others() {
        static RED: ManaCost = mana("{R}");
        let mut changes = CostChanges::default();
        changes.add(SpellCost::LessMana(&RED), 0);
        changes.add(SpellCost::LessColoredMana(&RED), 0);
        changes.add(SpellCost::Less(1), 0);
        let cost = changes.apply(mana("{3}{R}").map_generic(u64::from));
        assert_eq!(cost, mana("{1}").map_generic(u64::from));
    }

    /// Generic reductions leave the added symbols, and a reduction of their color takes them away.
    #[test]
    fn an_increase_of_colored_mana_comes_before_the_reductions() {
        static WHITE: ManaCost = mana("{W}");
        let changed = |cost, changes_made: &[SpellCost]| {
            let mut changes = CostChanges::default();
            for &change in changes_made {
                changes.add(change, 0);
            }
            assert!(!changes.is_none());
            changes.apply(mana(cost).map_generic(u64::from))
        };
        let more = SpellCost::MoreColoredMana(&WHITE);
        for (cost, changes, left) in [
            ("{0}", &[more][..], "{W}"),
            ("{1}{W}", &[more, more], "{1}{W}{W}{W}"),
            ("{1}{W}", &[SpellCost::Less(3), more], "{W}{W}"),
            ("{2}{U}", &[SpellCost::LessMana(&WHITE), more], "{2}{U}"),
            (
                "{2}{U}",
                &[SpellCost::LessColoredMana(&WHITE), more],
                "{2}{U}",
            ),
            ("{W/U}", &[more], "{W}{W/U}"),
            ("{1}{B/P}", &[more], "{1}{W}{B/P}"),
            ("{1}{W/P}", &[more, SpellCost::AtLeast(4)], "{2}{W}{W/P}"),
        ] {
            let left = mana(left).map_generic(u64::from);
            assert_eq!(changed(cost, changes), left, "{cost}");
        }
    }

    /// A hybrid symbol of a sacrificed permanent's cost takes away a symbol that an increase added.
    #[test]
    fn a_hybrid_reduction_is_read_for_the_raised_cost() {
        static BLUE: ManaCost = mana("{U}");
        let less = Less {
            generic: 0,
            mana: Some(mana("{W/U}")),
        };
        let mut changes = CostChanges::default();
        changes.add(SpellCost::MoreColoredMana(&BLUE), 0);
        let cost = changes.apply_with(mana("{3}{B}").map_generic(u64::from), Some(&less));
        assert_eq!(cost, mana("{3}{B}").map_generic(u64::from));
    }

    #[test]
    fn an_increase_comes_before_the_reduction() {
        let mut changes = CostChanges::default();
        changes.add(SpellCost::LessMana(&FIVE), 0);
        changes.add(SpellCost::More(3), 0);
        let cost = changes.apply(mana("{2}{W}").map_generic(u64::from));
        assert_eq!(cost, mana("{1}").map_generic(u64::from));
    }
}
