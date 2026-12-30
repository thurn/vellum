//! Attacking as though hasty ([`vellum_card::Governed::AttackAsThoughHasty`],
//! [`RuleKind::AttacksAsThoughHasty`]): a creature that summoning sickness keeps from attacking
//! may be declared as an attacker, of every defender or of the players a permanent names and their
//! planeswalkers (see CR 302.6, see CR 508.1a, see CR 702.10b). It doesn't gain haste, so its {T}
//! abilities stay barred.
//!
//! Implements: none. Reads waivers of summoning sickness for the declaration of attackers.

use vellum_card::{Governed, Keywords};

use crate::PlayerSet;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;

/// Whether summoning sickness keeps the creature in `slot`, with the keywords `keywords`, from
/// being declared as an attacker against every defender (see CR 508.1a): "each one must either
/// have haste or have been controlled by the active player continuously since the turn began."
#[inline]
pub fn sickness_stops<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    keywords: Keywords,
) -> bool {
    s.object(slot).is_summoning_sick()
        && !keywords.contains(Keywords::HASTE)
        && (t.rules_of(RuleKind::AttacksAsThoughHasty).is_empty() || !waived(s, t, slot))
}

/// Whether some defending player, or their planeswalker, may be attacked by the sick creature in
/// `slot` as though it had haste.
#[cold]
#[inline(never)]
fn waived<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    allowed(s, t, slot).is_none_or(|allowed| {
        (s.defending_players())
            .in_seat_order()
            .any(|player| allowed.contains(player))
    })
}

/// The only players, beside their planeswalkers, that summoning sickness leaves the creature in
/// `slot` to attack. None if it limits nothing: the creature is not sick, has haste, or may attack
/// every defender as though it did. One test in a game whose cards waive nothing.
#[inline]
pub(crate) fn limited_to<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Option<PlayerSet> {
    if t.rules_of(RuleKind::AttacksAsThoughHasty).is_empty()
        || !s.object(slot).is_summoning_sick()
        || s.derived(slot).keywords.contains(Keywords::HASTE)
    {
        return None;
    }
    allowed(s, t, slot)
}

/// Whom the rules in force let the creature in `slot` attack as though it had haste: none of the
/// players, the opponents of each permanent's controller that says "your opponents", or, as
/// None, every defender.
#[cold]
#[inline(never)]
fn allowed<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Option<PlayerSet> {
    let of_kind = t.rules_of(RuleKind::AttacksAsThoughHasty);
    let mut allowed = PlayerSet::NOBODY;
    if of_kind.is_empty() {
        return Some(allowed);
    }
    let everyone = super::any_rule_in_force(s, t, slot, of_kind, &mut |id, (_, you), _| {
        let Governed::AttackAsThoughHasty { defenders, .. } = t.rule(id).what else {
            return false;
        };
        // `RuleKind::of` accepts no players but each opponent.
        if defenders.is_some() {
            allowed = allowed.union(s.opponents_of(you));
        }
        defenders.is_none()
    });
    (!everyone).then_some(allowed)
}
