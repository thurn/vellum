//! The permanents that stay tapped during an untap step, as "Enchanted creature doesn't untap
//! during its controller's untap step." says.
//!
//! Implements: none. The untap step module implements untapping (see CR 502.3).

use super::{groups, object_rules, own_condition_holds, restricted_by_an_effect};
use crate::continuous::combat_rules::attached_ban;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;

/// Whether a static ability keeps the permanent in `slot` tapped during its controller's untap
/// step (see CR 502.3): its own, or that of an Aura or Equipment attached to it, "Enchanted
/// creature doesn't untap during its controller's untap step."
pub(crate) fn static_untap_lock<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let of_kind = t.rules_of(RuleKind::StaysTapped);
    let own = object_rules(s, t, slot).common(of_kind);
    // An Aura's "Enchanted creature doesn't untap" is not of the Aura, and "Islands don't
    // untap" is of whatever its filter accepts ([`untap_lock_apart`]).
    own.iter().any(|id| {
        t.rule(id).what.about() == Some(vellum_card::Objects::This)
            && own_condition_holds(s, t, slot, id)
    }) || attached_ban(s, t, slot, of_kind)
}

/// Whether something other than [`static_untap_lock`] keeps the permanent in `slot` tapped during
/// its controller's untap step: an effect started on it, or a rule of a set it is in, "Islands
/// don't untap during their controllers' untap steps." ([`groups`]).
pub(crate) fn untap_lock_apart<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    restricted_by_an_effect(s, slot, t.rules_of(RuleKind::StaysTapped))
        || groups::includes(s, t, slot, RuleKind::StaysTapped)
}

/// Whether a static rule or an ongoing effect keeps a permanent tapped during its controller's
/// untap step. The client uses this to mark a tapped permanent
/// (see [CR 502.3](https://yawgatog.com/resources/magic-rules/#R5023)): "effects can keep one or
/// more of a player's permanents from untapping."
pub fn stays_tapped_in_untap<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let kind = t.rules_of(RuleKind::StaysTapped);
    crate::turn::lacks_counters_to_untap(s, t, slot)
        || super::cant_untap(s, t, slot)
        || !kind.is_empty() && (static_untap_lock(s, t, slot) || untap_lock_apart(s, t, slot))
}
