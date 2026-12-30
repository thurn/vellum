//! How many attackers one creature may block: one, unless the creature or an attachment raises
//! its limit (see [CR 509.1a]): "For each of the chosen creatures, the defending player chooses one
//! creature for it to block that's attacking that player, a planeswalker they control, or a battle
//! they protect." Each ability that says "can block an additional creature each combat" adds its
//! own number, which "for each Equipment attached to this creature" counts anew each time.
//!
//! Every function here but [`multiple_blocks_possible`] is out of line, and is reached only in a game with a card that raises the
//! limit.
//!
//! Implements: none. The combat module declares the rules of declaring blockers.
//!
//! [CR 509.1a]: https://yawgatog.com/resources/magic-rules/#R5091a

use vellum_card::{Amount, Governed, Objects};

use super::super::combat_rules::attached_makers;
use super::{can_block_any_number, groups, maker_of, object_rules, own_condition_holds};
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
    let most = most_blocks(s, t, slot);
    if matches!(most, 1 | usize::MAX) {
        return if most == 1 { 0 } else { most };
    }
    let declared = s.object(slot).blocked_attackers().iter().count();
    most.saturating_sub(declared)
}

/// How many attackers the creature in `slot` may block in all: 1, or more if an ability says so,
/// with `usize::MAX` for "any number of creatures".
#[cold]
#[inline(never)]
pub(crate) fn most_blocks<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> usize {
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
    additional(s, t, slot).saturating_add(1)
}

/// How many attackers the creature in `slot`, its attachments, the permanents that say it of a
/// group the creature is in and the resolved effects on it let it block besides the first
/// ([`Governed::BlockAdditional`], [`Governed::BlockAdditionalAmount`]). Each effect adds its own
/// number, as each ability does. A counted number is read of the permanent with the ability.
fn additional<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> usize {
    let of_kind = t.rules_of(RuleKind::BlockAdditional);
    if of_kind.is_empty() {
        return 0;
    }
    let own = object_rules(s, t, slot);
    let mut total = 0_usize;
    for id in of_kind.iter() {
        let what = t.rule(id).what;
        if what.about() == Some(Objects::AttachedTo) {
            // Two copies share a rule number but each raises the limit (see CR 509.1a).
            for maker in attached_makers(s, t, slot, id) {
                total = total.saturating_add(raised_by(s, t, Some(maker), what));
            }
        } else if what.group().is_none()
            && own.contains(id)
            && (!s.abilities_may_be_lost() || maker_of(s, t, slot, id).is_some())
            && own_condition_holds(s, t, slot, id)
        {
            total = total.saturating_add(raised_by(s, t, Some(slot), what));
        }
    }
    // "Each creature you control can block an additional creature each combat." is read of the
    // blocker for the controller of each permanent that says it (see CR 109.5, see CR 509.1a).
    // Each token of a stack is a permanent with the ability, so each adds its number, but for the
    // blocker itself where the ability says "each other creature".
    let number = |maker: Option<L::Slot>, id| {
        let what = t.rule(id).what;
        let more = u32::try_from(raised_by(s, t, maker, what)).unwrap_or(u32::MAX);
        let itself = maker == Some(slot) && what.group().is_some_and(|group| group.other);
        let makers = maker.map_or(1, |maker| s.multiplicity(maker) - u64::from(itself));
        more.saturating_mul(u32::try_from(makers).unwrap_or(u32::MAX))
    };
    let of_groups = groups::total(s, t, slot, RuleKind::BlockAdditional, &number);
    total = total.saturating_add(usize::try_from(of_groups).unwrap_or(usize::MAX));
    for id in s.object_rules_each(s.object_ref(slot), of_kind) {
        if let Governed::BlockAdditional(_, more) = t.rule(id).what {
            total = total.saturating_add(usize::from(more));
        }
    }
    total
}

/// How many more attackers the rule `what` lets each creature it is about block: a printed number,
/// or an amount as it is now for `maker`, the permanent with the ability, and its controller. The
/// definition check gives an amount only to a static ability, so a resolved effect, which has no
/// `maker`, never says one.
fn raised_by<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    maker: Option<L::Slot>,
    what: Governed,
) -> usize {
    if let Governed::BlockAdditional(_, more) = what {
        return usize::from(more);
    }
    let Governed::BlockAdditionalAmount(_, amount) = what else {
        unreachable!("a rule of kind BlockAdditional");
    };
    maker.map_or(0, |maker| counted(s, t, maker, *amount))
}

/// `amount` as it is now for the permanent in `maker`: "for each Equipment attached to this
/// creature". One too large to count lifts the limit. Out of line: only a game with a card whose
/// number is counted comes here.
#[cold]
#[inline(never)]
fn counted<L: Layout>(s: &State<L>, t: &GameTable, maker: L::Slot, amount: Amount) -> usize {
    crate::interpret::amount_for(s, t, maker, s.controller(maker), amount)
        .map_or(usize::MAX, |n| usize::try_from(n).unwrap_or(usize::MAX))
}
