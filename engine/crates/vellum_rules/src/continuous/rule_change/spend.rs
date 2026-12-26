//! The rule changes that let a player spend mana as though it were mana of any color, or mana of
//! any type, when paying costs.
//!
//! Implements: none. It reads the rule changes in force.

use vellum_card::mana::{HybridCounts as _, SymbolCount};
use vellum_card::{Governed, ManaCost, Objects};

use super::{maker_of, player_rules_of};
use crate::filter::{self, Evaluate};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, Rules, State};
use crate::table::GameTable;

/// What mana pays the symbols of an activation's cost under a rule change
/// ([`spends_to_activate`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SpendsToActivate {
    /// Each symbol asks for its own kind of mana: no rule change says otherwise.
    AsPrinted,
    /// "As though it were mana of any color": any mana pays a colored or hybrid symbol, and a
    /// `{C}` symbol still takes colorless mana (see CR 107.4c).
    AnyColor,
    /// "Mana of any type can be spent": any mana pays every symbol, `{C}` too.
    AnyType,
}

impl SpendsToActivate {
    /// Whether some symbol may be paid with mana of another kind.
    #[inline]
    #[must_use]
    pub fn is_changed(self) -> bool {
        self != SpendsToActivate::AsPrinted
    }

    /// `cost` with each symbol that any mana pays moved into its generic part. The cost itself
    /// doesn't change (see CR 609.4b).
    #[inline]
    #[must_use]
    pub fn matched(self, cost: ManaCost) -> ManaCost {
        match self {
            SpendsToActivate::AsPrinted => cost,
            SpendsToActivate::AnyColor => cost.as_any_color(),
            SpendsToActivate::AnyType => (cost.map_generic(u64::from).as_any_type())
                .map_generic(|n| u8::try_from(n).unwrap_or(u8::MAX)),
        }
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
    if !rules.is_empty() && !s.rules_for(player).common(rules).is_empty() {
        SpendsToActivate::AnyColor
    } else {
        SpendsToActivate::AsPrinted
    }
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
    if !spends_for_anything(s, t, player).is_changed() {
        return Ok(cost);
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
    all.max(spends_under(s, t, active, player, source))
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
            let spends = if let Governed::SpendAsAnyColor(filter) = rule.what
                && filter.matches(s, t, source, d.controller, &s.words_of(maker))
            {
                SpendsToActivate::AnyColor
            } else if let Governed::SpendAnyTypeToActivate(Objects::This) = rule.what
                && source == maker
            {
                SpendsToActivate::AnyType
            } else {
                continue;
            };
            widest = widest.max(spends);
        }
    }
    widest
}
