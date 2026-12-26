//! How many attackers one creature may block: one, unless the creature or an attachment raises
//! its limit (see [CR 509.1a]): "For each of the chosen creatures, the defending player chooses one
//! creature for it to block that's attacking that player, a planeswalker they control, or a battle
//! they protect." Each ability that says "can block an additional creature each combat" adds its
//! own number.
//!
//! Every function here but [`multiple_blocks_possible`] is out of line, and is reached only in a game with a card that raises the
//! limit.
//!
//! Implements: none. The combat module declares the rules of declaring blockers.
//!
//! [CR 509.1a]: https://yawgatog.com/resources/magic-rules/#R5091a

use vellum_card::{Governed, Objects};

use super::super::combat_rules::attached_makers;
use super::{can_block_any_number, maker_of, object_rules, own_condition_holds};
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;

/// Whether a card of this game allows a blocker to choose more than one attacker (see CR 509.1a).
#[inline]
pub(crate) fn multiple_blocks_possible(t: &GameTable) -> bool {
    let several = t.rules_of(RuleKind::BlockAnyNumber);
    !several
        .union(t.rules_of(RuleKind::BlockAdditional))
        .is_empty()
}

/// How many more attackers the creature in `slot` may be declared to block, past those it blocks
/// already, if an ability lets it block more than one: `usize::MAX` for "any number of creatures".
/// 0 for a creature that no such ability is about, whether or not it blocks yet.
#[cold]
#[inline(never)]
pub(crate) fn more_blocks<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> usize {
    // See CR 509.1a: "For each of the chosen creatures, the defending player chooses one
    // creature for it to block". A resolving spell can lift that limit for its target.
    let grants = t.rules_of(RuleKind::BlockAnyNumber);
    if can_block_any_number(s, t, slot)
        || (!grants.is_empty()
            && !s
                .effect_rules_on(s.object_ref(slot))
                .common(grants)
                .is_empty())
    {
        return usize::MAX;
    }
    let additional = additional(s, t, slot);
    if additional == 0 {
        return 0;
    }
    let declared = s.object(slot).blocked_attackers().iter().count();
    (1 + additional).saturating_sub(declared)
}

/// How many attackers the creature in `slot`, its attachments and the resolved effects on it let it
/// block besides the first ([`Governed::BlockAdditional`]). Each effect adds its own number, as
/// each ability does.
fn additional<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> usize {
    let of_kind = t.rules_of(RuleKind::BlockAdditional);
    if of_kind.is_empty() {
        return 0;
    }
    let own = object_rules(s, t, slot);
    let mut total = 0;
    for id in of_kind.iter() {
        let Governed::BlockAdditional(who, more) = t.rule(id).what else {
            unreachable!("a rule of kind BlockAdditional");
        };
        if who == Objects::AttachedTo {
            // Two copies share a rule number but each raises the limit (see CR 509.1a).
            total += usize::from(more) * attached_makers(s, t, slot, id).count();
        } else if own.contains(id)
            && (!s.abilities_may_be_lost() || maker_of(s, t, slot, id).is_some())
            && own_condition_holds(s, t, slot, id)
        {
            total += usize::from(more);
        }
    }
    for id in s.object_rules_each(s.object_ref(slot), of_kind) {
        if let Governed::BlockAdditional(_, more) = t.rule(id).what {
            total += usize::from(more);
        }
    }
    total
}
