//! Whether a creature can't block, or can block any number of attackers.
//!
//! Implements: none. The combat module declares blocking (see CR 509.1).

use super::{groups, maker_of, object_rules, own_condition_holds, restricted_by_an_effect};
use crate::continuous::combat_rules;
use crate::continuous::combat_rules::attached_makers;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;

/// Whether the creature in `slot` can't block, as "This creature can't block." and
/// "Enchanted creature can't attack or block." say (see [CR 509.1a]): "The defending player
/// chooses which creatures they control, if any, will block." A prohibition beats a
/// permission (see [CR 101.2]): "When a rule or effect allows or directs something to happen,
/// and another effect states that it can't happen, the "can't" effect takes precedence."
/// Made by a static ability of its own about itself, or of an Aura or Equipment attached to
/// it about the creature it is attached to ([`combat_rules::attached_ban`]), whose
/// condition holds; or started on the creature by a resolved effect, "Target creature can't
/// block this turn." ([`restricted_by_an_effect`]); or of a set it is in, "Creatures without
/// flying can't block this turn." ([`groups`]).
///
/// [CR 509.1a]: https://yawgatog.com/resources/magic-rules/#R5091a
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
#[inline]
pub(crate) fn cant_block<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let of_kind = t.rules_of(RuleKind::CantBlock);
    if of_kind.is_empty() {
        return false;
    }
    let own = object_rules(s, t, slot).common(of_kind);
    own.iter().any(|id| {
        t.rule(id).what.about() == Some(vellum_card::Objects::This)
            && own_condition_holds(s, t, slot, id)
    }) || combat_rules::attached_ban(s, t, slot, of_kind)
        || restricted_by_an_effect(s, slot, of_kind)
        || groups::includes(s, t, slot, RuleKind::CantBlock)
}

/// Whether a static ability of the creature, or of a permanent attached to it, lets it block any
/// number of attackers (see CR 509.1a).
#[cold]
pub(crate) fn can_block_any_number<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let of_kind = t.rules_of(RuleKind::BlockAnyNumber);
    if of_kind.is_empty() {
        return false;
    }
    let own = object_rules(s, t, slot).common(of_kind);
    own.iter().any(|id| {
        t.rule(id).what.about() == Some(vellum_card::Objects::This)
            && (!s.abilities_may_be_lost() || maker_of(s, t, slot, id).is_some())
            && own_condition_holds(s, t, slot, id)
    }) || of_kind.iter().any(|id| {
        // "Enchanted creature can block any number of creatures." is the Aura's ability, so
        // the creature losing its abilities doesn't end it (see CR 613.1f).
        t.rule(id).what.about() == Some(vellum_card::Objects::AttachedTo)
            && attached_makers(s, t, slot, id).next().is_some()
    })
}
