//! The rule changes that let a player spend mana as though it were mana of any color, or mana of
//! any type, to activate abilities.
//!
//! Implements: none. It reads the rule changes in force.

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

/// How `player` may spend mana to activate abilities of `source` under the rule changes in force:
/// "You may spend mana as though it were mana of any color to activate abilities of creatures you
/// control." or "Mana of any type can be spent to activate Sharkey's abilities." The widest of
/// several applies. One test while no card in the game makes such a change.
#[inline]
pub fn spends_to_activate<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    source: L::Slot,
) -> SpendsToActivate {
    let of_kind = t.rules_of(RuleKind::SpendAsAnyColor);
    if of_kind.is_empty() {
        return SpendsToActivate::AsPrinted;
    }
    let active = s.rules_for(player).common(of_kind);
    if active.is_empty() {
        return SpendsToActivate::AsPrinted;
    }
    spends_under(s, t, active, player, source)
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
