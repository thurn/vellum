//! The changes to what spells cost that resolved effects make for a player, as "Face-down spells
//! you cast this turn cost {1} less to cast." does.
//!
//! Implements: none. Adds up the Effects store's entries of spell-cost rule changes.

use vellum_card::{Face, Governed};
use vellum_kernel::layout::Layout;
use vellum_kernel::rule_changes::Rules;

use super::super::rule_change::accepts;
use super::changes::CostChanges;
use super::{cast_from_its_zone, would_be_the_nth};
use crate::ids::Seat;
use crate::state::State;
use crate::table::GameTable;

/// Adds the changes that the effects which started `rules` for `player` make to what casting
/// `spell` with `face` costs. Each effect counts, so two that each say "cost {1} less" take {2}
/// off (see [CR 601.2f]): "If multiple cost reductions apply, the player may apply them in any
/// order." None reads the object that started it: the card table refuses one that does.
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn add<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    rules: Rules,
    player: Seat,
    spell: L::Slot,
    face: &Face,
    x: u64,
    changes: &mut CostChanges,
) {
    for id in s.started_rules_each(player, rules) {
        let Governed::SpellCosts { spells, change, .. } = t.rule(id).what else {
            unreachable!("a rule change about what a spell costs");
        };
        if accepts(spells, face, x)
            && cast_from_its_zone(s, t, player, spell, spells)
            && would_be_the_nth(s, t, id, player)
        {
            changes.add(change, 0);
        }
    }
}
