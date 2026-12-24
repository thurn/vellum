//! The rule changes that let a player spend mana as though it were mana of any color.
//!
//! Implements: none. It reads the rule changes in force.

use vellum_card::Governed;

use super::{maker_of, player_rules_of};
use crate::filter::{self, Evaluate};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, Rules, State};
use crate::table::GameTable;

/// Whether a rule change in force lets `player` spend mana as though it were mana of any
/// color to activate abilities of `source`, as "You may spend mana as though it were mana of
/// any color to activate abilities of creatures you control." does. One test while no card in
/// the game makes such a change.
#[inline]
pub fn spends_as_any_color<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    source: L::Slot,
) -> bool {
    let of_kind = t.rules_of(RuleKind::SpendAsAnyColor);
    if of_kind.is_empty() {
        return false;
    }
    let active = s.rules_for(player).common(of_kind);
    !active.is_empty() && spends_as_any_color_slow(s, t, active, player, source)
}

/// Out of line: only a player with a spend-as-any-color rule in force comes here.
#[cold]
#[inline(never)]
fn spends_as_any_color_slow<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    active: Rules,
    player: Seat,
    source: L::Slot,
) -> bool {
    let lost = s.any_abilities_lost();
    s.permanents_with_derived().any(|(maker, d)| {
        let made = player_rules_of(s, t, maker).common(active);
        made.iter().any(|id| {
            let rule = t.rule(id);
            let Governed::SpendAsAnyColor(filter) = rule.what else {
                unreachable!("a rule change of the kind that spends mana as any color");
            };
            filter::is_for(&rule.players, player, d.controller)
                && (!lost || maker_of(s, t, maker, id).is_some())
                && filter.matches(s, t, source, d.controller, &s.words_of(maker))
        })
    })
}
