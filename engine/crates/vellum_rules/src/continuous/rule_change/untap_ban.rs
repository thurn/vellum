//! Which permanents can't become untapped.
//!
//! Implements: none. Reads the rule changes that keep a permanent from untapping.

use vellum_card::Objects;

use super::restricted_by_an_effect;
use super::sacrifice::says_of_itself;
use crate::continuous::combat_rules::attached_ban;
use crate::layout::Layout;
use crate::state::{RuleKind, Rules, State};
use crate::table::GameTable;

/// Whether the permanent in `slot` can't become untapped, as an ability of its own or of what is
/// attached to it, or a resolved effect about it, says (see [CR 101.2]): "When a rule or effect allows or directs something to
/// happen, and another effect states that it can't happen, the "can't" effect takes precedence."
/// One test while no card of the game says it.
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
#[inline]
pub(crate) fn cant_untap<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let of_kind = t.rules_of(RuleKind::CantUntap);
    !of_kind.is_empty() && said_of(s, t, slot, of_kind)
}

/// [`cant_untap`] in a game with a card that says it, of `of_kind`.
#[cold]
#[inline(never)]
fn said_of<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, of_kind: Rules) -> bool {
    let about_itself = (of_kind.iter())
        .filter(|&id| t.rule(id).what.about() == Some(Objects::This))
        .fold(Rules::NONE, Rules::with);
    restricted_by_an_effect(s, slot, of_kind)
        || (!about_itself.is_empty() && says_of_itself(s, t, slot, about_itself))
        || attached_ban(s, t, slot, of_kind)
}
