//! The rule changes that let a player spend mana as though it were mana of any color, or mana of
//! any type, when paying costs.
//!
//! Implements: none. It reads the rule changes in force.

use vellum_card::mana::{HybridCounts as _, SymbolCount};
use vellum_card::{Colors, Filter, Governed, LentSpending, ManaColor, ManaCost, Objects};

use super::{color_as, maker_of, player_rules_of};
use crate::filter::{self, Evaluate};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::mana::Paying;
use crate::state::{RuleKind, Rules, State};
use crate::table::GameTable;

/// What mana pays the symbols of an activation's cost under a rule change
/// ([`spends_to_activate`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SpendsToActivate {
    /// Each symbol asks for its own kind of mana: no rule change says otherwise.
    AsPrinted,
    /// "You may spend white mana as though it were red mana": mana of the color `from` pays a symbol
    /// that mana of any of the colors in `to` does, too. Permissions about one color add up
    /// ([`SpendsToActivate::and`]).
    ColorAs { from: ManaColor, to: Colors },
    /// "You may spend blue mana as though it were mana of any color": mana of this color pays any
    /// colored symbol too, and a `{C}` symbol still takes colorless mana (see CR 107.4c).
    FromColor(ManaColor),
    /// "As though it were mana of any color": any mana pays a colored or hybrid symbol, and a
    /// `{C}` symbol still takes colorless mana (see CR 107.4c).
    AnyColor,
    /// "You may spend white mana as though it were mana of any color. You may spend other mana only
    /// as though it were colorless mana": mana of this color pays any colored symbol and no `{C}`,
    /// and any other mana pays `{C}` symbols and generic mana. It limits what a permission about
    /// colors lets a player spend (see CR 101.2), so it is the wider of the two here. Not a
    /// permission for mana of any type: colorless mana is of a type, so mana spent as though it were
    /// colorless pays any symbol then.
    OnlyAs(ManaColor),
    /// "Mana of any type can be spent": any mana pays every symbol, `{C}` too.
    AnyType,
}

impl SpendsToActivate {
    /// The wider of this and what the effect that lent the ability lets the player spend
    /// ([`vellum_card::Lends::spending`]).
    #[inline]
    #[must_use]
    pub(crate) fn or_lent(self, lent: Option<LentSpending>) -> Self {
        match lent {
            Some(LentSpending::AnyMana) => self.max(SpendsToActivate::AnyColor),
            Some(LentSpending::Mana(color)) => self.max(SpendsToActivate::FromColor(color)),
            None => self,
        }
    }

    /// What a player may spend who has both permissions: "you may spend white mana as though it were
    /// red mana" and the same of blue mana together let white mana pay for either. Of any others, it is
    /// the wider one.
    #[must_use]
    pub(crate) fn and(self, other: Self) -> Self {
        match (self, other) {
            (
                SpendsToActivate::ColorAs { from, to },
                SpendsToActivate::ColorAs {
                    from: same,
                    to: too,
                },
            ) if from == same => SpendsToActivate::ColorAs {
                from,
                to: to.union(too),
            },
            _ => self.max(other),
        }
    }

    /// What [`Governed::SpendColorAsColor`] says.
    pub(crate) fn one_as(from: ManaColor, to: ManaColor) -> Self {
        SpendsToActivate::ColorAs {
            from,
            to: Colors(Colors::ALL.0 & 1 << to.index()),
        }
    }

    /// Whether some symbol may be paid with mana of another kind.
    #[inline]
    #[must_use]
    pub fn is_changed(self) -> bool {
        self != SpendsToActivate::AsPrinted
    }

    /// Whether mana of some color may not pay a symbol of its own color, so that a player who could
    /// pay the cost as printed may be unable to pay it.
    #[inline]
    pub(crate) fn limits(self) -> bool {
        matches!(self, SpendsToActivate::OnlyAs(_))
    }

    /// `cost` with each symbol that any mana pays moved into its generic part, and each that
    /// one more color pays as the hybrid symbol of the two. The cost itself
    /// doesn't change (see CR 609.4b). Where one color pays any other, this is the first of the
    /// costs that say what pays it ([`SpendsToActivate::ways`]).
    #[inline]
    #[must_use]
    pub fn matched(self, cost: ManaCost) -> ManaCost {
        match self {
            SpendsToActivate::AsPrinted => cost,
            SpendsToActivate::ColorAs { from, to } => cost.with_color_as(from, to),
            SpendsToActivate::FromColor(color) => cost.with_color_as_any(color),
            SpendsToActivate::AnyColor => cost.as_any_color(),
            SpendsToActivate::OnlyAs(color) => cost.paid_only_as(color),
            SpendsToActivate::AnyType => (cost.map_generic(u64::from).as_any_type())
                .map_generic(|n| u8::try_from(n).unwrap_or(u8::MAX)),
        }
    }

    /// The costs that a cost can be paid as, of which `matched` is the first
    /// ([`SpendsToActivate::matched`]): it alone, but where one color pays any other. There a cost
    /// can't say that blue mana pays `{R/W}` too, so `{U}` is a cost of its own
    /// ([`ManaCost::ways_with_color_as_any`]).
    #[inline]
    pub(crate) fn ways<N: Copy, S: SymbolCount>(
        self,
        matched: ManaCost<N, S>,
    ) -> impl Iterator<Item = ManaCost<N, S>> {
        // Only beside a hybrid or snow symbol is a symbol left as it was.
        let several = matches!(
            self,
            SpendsToActivate::ColorAs { .. } | SpendsToActivate::FromColor(_)
        ) && !matched.hybrid.is_empty();
        let others = (several.then_some(self).into_iter())
            .flat_map(move |spends| spends.ways_beside(matched));
        std::iter::once(matched).chain(others)
    }

    /// The costs of [`SpendsToActivate::ways`] after the first.
    #[cold]
    #[inline(never)]
    fn ways_beside<N: Copy, S: SymbolCount>(self, matched: ManaCost<N, S>) -> Vec<ManaCost<N, S>> {
        match self {
            SpendsToActivate::FromColor(color) => {
                matched.ways_with_color_as_any(color).skip(1).collect()
            }
            SpendsToActivate::ColorAs { from, to } => {
                matched.ways_with_color_as(from, to).skip(1).collect()
            }
            SpendsToActivate::AsPrinted
            | SpendsToActivate::AnyColor
            | SpendsToActivate::OnlyAs(_)
            | SpendsToActivate::AnyType => Vec::new(),
        }
    }

    /// Whether one mana of `kind` pays a symbol that mana of the kinds in `kinds` pays, a bit each.
    fn takes(self, kind: usize, kinds: u8) -> bool {
        const COLORS: u8 = 0b1_1111;
        const COLORLESS: u8 = 1 << ManaColor::Colorless as u8;
        if let SpendsToActivate::OnlyAs(color) = self {
            let of = if color.index() == kind {
                COLORS
            } else {
                COLORLESS
            };
            return kinds & of != 0;
        }
        kinds & (1 << kind) != 0
            || match self {
                SpendsToActivate::AsPrinted | SpendsToActivate::OnlyAs(_) => false,
                SpendsToActivate::ColorAs { from, to } => from.index() == kind && kinds & to.0 != 0,
                SpendsToActivate::FromColor(color) => color.index() == kind && kinds & COLORS != 0,
                SpendsToActivate::AnyColor => kinds & COLORS != 0,
                SpendsToActivate::AnyType => true,
            }
    }

    /// What one mana of `kind` could pay of `cost`, as printed: a symbol of its kind first, then the
    /// other symbols that it pays, generic mana, and {S} last, which only mana of a snow source
    /// pays. Each is a cost of that one mana, beside what is then left of `cost`.
    #[cold]
    #[inline(never)]
    pub(crate) fn paying_one<N: vellum_kernel::UnsignedNumber, S: SymbolCount>(
        self,
        cost: ManaCost<N, S>,
        kind: usize,
    ) -> Vec<(ManaCost<N, S>, ManaCost<N, S>)> {
        let nothing = ManaCost {
            generic: N::ZERO,
            symbols: [S::NO_SYMBOLS; 6],
            x: 0,
            hybrid: S::Hybrid::default(),
        };
        let (mut symbol, mut generic) = (nothing, nothing);
        symbol.symbols[kind] = S::from(1);
        generic.generic = N::ONE;
        let mut out = Vec::new();
        for of in std::iter::once(kind).chain((0..6).filter(|&of| of != kind)) {
            if cost.symbols[of] != S::NO_SYMBOLS && self.takes(kind, 1 << of) {
                let mut rest = cost;
                rest.symbols[of] -= S::from(1);
                out.push((symbol, rest));
            }
        }
        if kind == 5 && cost.hybrid.has_colorless_hybrid() {
            let halves = (0..5).filter_map(|of| cost.paying_half_with_colorless(of));
            out.extend(halves.map(|rest| (symbol, rest)));
        }
        for (pair, _) in cost.hybrid.pairs() {
            if self.takes(kind, pair) {
                let hybrid = cost.hybrid.without_one(pair);
                out.push((symbol, ManaCost { hybrid, ..cost }));
            }
        }
        let monocolored = cost.hybrid.monocolored();
        let after = |(left, more): (vellum_card::Monocolored, u8)| {
            let mut rest = cost;
            rest.hybrid = cost.hybrid.with_monocolored(left);
            rest.generic += N::from(more);
            rest
        };
        for of in (0..5).filter(|&of| self.takes(kind, 1 << of)) {
            if let Some(left) = monocolored.paying_color(of) {
                out.push((symbol, after(left)));
            }
        }
        if !cost.generic.is_zero() {
            let mut rest = cost;
            rest.generic -= N::ONE;
            out.push((generic, rest));
        } else if !monocolored.is_empty() {
            out.push((generic, after(monocolored.paying_generic(1))));
        }
        if let Some(left) = cost.snow().checked_sub(1) {
            out.push((nothing.with_snow(1), cost.with_snow(left)));
        }
        out
    }

    /// [`unpaid`] of the price of a mana ability, which one color may pay the symbols of the others
    /// of: what is left of the `printed` symbols once one mana paid some of `matched`, one of its
    /// [`SpendsToActivate::ways`], and left `left` of it.
    pub(crate) fn unpaid(self, printed: ManaCost, matched: ManaCost, left: ManaCost) -> ManaCost {
        if !matches!(
            self,
            SpendsToActivate::ColorAs { .. }
                | SpendsToActivate::FromColor(_)
                | SpendsToActivate::OnlyAs(_)
        ) {
            return unpaid(printed, matched, left);
        }
        if left == matched {
            return printed;
        }
        (0..6)
            .flat_map(|kind| self.paying_one(printed, kind))
            .map(|(_, rest)| rest)
            .find(|&rest| self.ways(self.matched(rest)).any(|way| way == left))
            .unwrap_or(left)
    }
}

/// How `player` may pay any cost (see [CR 609.4b]): "this affects only how the player may
/// pay a cost. It doesn't change that cost, and it doesn't change what mana was actually spent
/// to pay that cost." The layers already found the players affected by these unfiltered rules.
///
/// [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b
#[inline]
pub(crate) fn spends_for_anything<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> SpendsToActivate {
    let rules = t.rules_of(RuleKind::SpendAsAnyColorForAnything);
    if rules.is_empty() {
        return SpendsToActivate::AsPrinted;
    }
    let says = |id| {
        if let Governed::SpendOnlyAs { color } = t.rule(id).what {
            SpendsToActivate::OnlyAs(color)
        } else if let Governed::SpendColorAsColor { from, to } = t.rule(id).what {
            SpendsToActivate::one_as(from, to)
        } else {
            SpendsToActivate::AnyColor
        }
    };
    (s.rules_for(player).common(rules).iter())
        .map(says)
        .fold(SpendsToActivate::AsPrinted, SpendsToActivate::and)
}

/// A special action or combat payment can have a larger generic part than a printed cost.
/// Match its symbols after choosing any life payment, keeping the printed cost for the prompt.
#[inline]
pub(crate) fn as_paid<L: Layout, N: vellum_kernel::UnsignedNumber, S: SymbolCount>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost<N, S>,
) -> Result<ManaCost<N, S>, crate::fixed::Full> {
    match spends_for_anything(s, t, player) {
        SpendsToActivate::AsPrinted => return Ok(cost),
        SpendsToActivate::OnlyAs(color) => return Ok(cost.paid_only_as(color)),
        SpendsToActivate::ColorAs { from, to } => {
            return Ok(color_as::way_to_pay(
                s,
                t,
                player,
                cost,
                from,
                to,
                Paying::NOTHING,
            ));
        }
        SpendsToActivate::FromColor(_) | SpendsToActivate::AnyColor | SpendsToActivate::AnyType => {
        }
    }
    let (count, left) = cost.in_any_color();
    let added = N::try_from_u64(count).ok_or(crate::fixed::Full::here())?;
    let generic = cost
        .generic
        .checked_add(added)
        .ok_or(crate::fixed::Full::here())?;
    Ok(left.map_generic(|_| generic))
}

/// Keep the original symbols for the next manual payment. Floating mana pays nothing.
/// A unit spent on a symbol that any mana can pay removes one such symbol, while a
/// colorless or snow requirement disappears only when the solver paid it (see CR 609.4b).
#[inline]
pub(crate) fn unpaid<N: vellum_kernel::UnsignedNumber, S: SymbolCount>(
    mut printed: ManaCost<N, S>,
    matched: ManaCost<N, S>,
    left: ManaCost<N, S>,
) -> ManaCost<N, S> {
    if printed == matched {
        return left;
    }
    if left == matched {
        return printed;
    }
    // Mana that pays symbols it doesn't name makes them generic, unless it is all of one color: then
    // they are symbols of that color, and say already what pays the rest.
    if printed.generic == matched.generic {
        return left;
    }
    if left.generic < matched.generic {
        let colors = printed.hybrid.colors();
        let kind = (0..5).find(|&i| printed.symbols[i] != S::NO_SYMBOLS || colors & (1 << i) != 0);
        let paid = crate::mana::pay_unit(&mut printed, kind.unwrap_or(0));
        debug_assert!(paid);
    } else {
        printed.symbols[5] = left.symbols[5];
        printed.hybrid = printed.hybrid.with_snow(left.snow());
    }
    printed
}

/// How `player` may spend mana to activate `ability` of `slot`: under the rule changes in force
/// ([`spends_to_activate`]), or as mana of any color where the ability was lent so
/// ([`vellum_card::Lends::spending`]).
#[inline]
pub(crate) fn spends_on_ability<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: vellum_card::ObjectAbility,
) -> SpendsToActivate {
    spends_to_activate(s, t, player, slot).or_lent(s.lent_spending(t, ability))
}

/// How `player` may spend mana to activate abilities of `source` under the rule changes in force:
/// "You may spend mana as though it were mana of any color to activate abilities of creatures you
/// control." or "Mana of any type can be spent to activate Sharkey's abilities." The widest of
/// several applies. Only filtered rules need a source.
#[inline]
pub fn spends_to_activate<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    source: L::Slot,
) -> SpendsToActivate {
    let all = spends_for_anything(s, t, player);
    let of_kind = t.rules_of(RuleKind::SpendAsAnyColor);
    if of_kind.is_empty() || !s.object(source).on_battlefield() {
        return all;
    }
    let active = s.rules_for(player).common(of_kind);
    if active.is_empty() {
        return all;
    }
    all.and(spends_under(s, t, active, player, source))
}

/// Out of line: only a player with such a rule in force comes here.
#[cold]
#[inline(never)]
fn spends_under<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    active: Rules,
    player: Seat,
    source: L::Slot,
) -> SpendsToActivate {
    let lost = s.any_abilities_lost();
    let mut widest = SpendsToActivate::AsPrinted;
    for (maker, d) in s.permanents_with_derived() {
        for id in player_rules_of(s, t, maker).common(active).iter() {
            let rule = t.rule(id);
            if !filter::is_for(&rule.players, player, d.controller)
                || (lost && maker_of(s, t, maker, id).is_none())
            {
                continue;
            }
            // "This artifact's abilities" is the maker's own (see CR 609.4b), which a filter can't
            // tell without it.
            let spends = if let Governed::SpendAsAnyColor(Filter::OneOf(&Objects::This)) = rule.what
                && source == maker
            {
                SpendsToActivate::AnyColor
            } else if let Governed::SpendAsAnyColor(filter) = rule.what
                && filter.matches(s, t, source, d.controller, &s.words_of(maker))
            {
                SpendsToActivate::AnyColor
            } else if let Governed::SpendAnyTypeToActivate(Objects::This) = rule.what
                && source == maker
            {
                SpendsToActivate::AnyType
            } else if let Governed::SpendColorAsAnyColor(color, Objects::This) = rule.what
                && source == maker
            {
                SpendsToActivate::FromColor(color)
            } else {
                continue;
            };
            widest = widest.max(spends);
        }
    }
    widest
}
