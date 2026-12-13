//! The restrictions on which creatures may block an attacker and how many
//! ([`vellum_card::Governed::BlockedBy`]), in force as blockers are declared (see [CR 509.1b]):
//! "The defending player checks each creature they control to see whether it's affected by any
//! restrictions (effects that say a creature can't block, or that it can't block unless some
//! condition is met). If any restrictions are being disobeyed, the declaration of blockers is
//! illegal." A game whose cards say none asks one test of its table.
//!
//! [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
//!
//! Implements: none. Reads the restrictions for the declaration of blockers.

use vellum_card::{BlockedBy, Governed, Objects, Words};

use super::combat_rules_on;
use crate::continuous::rule_change::{maker_of, object_rules, own_condition_holds};
use crate::filter::Evaluate;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, Rules, State};
use crate::table::GameTable;

/// Whether a restriction on `attacker` refuses `blocker` as one of its blockers: "can't be
/// blocked by Walls" of a Wall, "can't be blocked except by creatures with flying" of a
/// creature without flying, or "can't be blocked by creatures with greater power" of one with
/// greater power (see [CR 509.1b]). Read as blockers are declared, so a blocker whose power
/// or types change afterwards stays blocking. One test while no card of the game says it.
///
/// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
#[inline]
pub(crate) fn refuses_blocker<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
    blocker: L::Slot,
) -> bool {
    let of_kind = t.rules_of(RuleKind::BlockedBy);
    !of_kind.is_empty() && refused_in_force(s, t, attacker, blocker, of_kind)
}

#[cold]
#[inline(never)]
fn refused_in_force<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
    blocker: L::Slot,
    of_kind: Rules,
) -> bool {
    any_in_force(s, t, attacker, of_kind, |by, you, words| match by {
        BlockedBy::Matching(filter) => filter.matches(s, t, blocker, you, words),
        BlockedBy::OnlyMatching(filter) => !filter.matches(s, t, blocker, you, words),
        BlockedBy::GreaterPower => greater_power_cant_block(s, t, attacker, blocker),
        BlockedBy::AtLeast(_) | BlockedBy::AtMost(_) => false,
    })
}

/// Whether `blocker` has greater power than `attacker`, which "can't be blocked by creatures
/// with greater power" refuses ([`BlockedBy::GreaterPower`]). Power is compared as blockers
/// are declared.
fn greater_power_cant_block<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
    blocker: L::Slot,
) -> bool {
    s.power(t, blocker) > s.power(t, attacker)
}

/// The fewest and the most creatures that may block `attacker` under its restrictions, menace
/// aside: the largest "except by N or more creatures" and the smallest "by more than N
/// creatures" (see [CR 509.1b]). `(1, u16::MAX)` while no restriction says either. With a
/// minimum above the maximum, no creature can block it.
///
/// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
#[inline]
pub(crate) fn blocker_bounds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
) -> (u16, u16) {
    let of_kind = t.rules_of(RuleKind::BlockedBy);
    if of_kind.is_empty() {
        return (1, u16::MAX);
    }
    bounds_in_force(s, t, attacker, of_kind)
}

#[cold]
#[inline(never)]
fn bounds_in_force<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
    of_kind: Rules,
) -> (u16, u16) {
    let (mut least, mut most) = (1, u16::MAX);
    any_in_force(s, t, attacker, of_kind, |by, _, _| {
        match by {
            BlockedBy::AtLeast(n) => least = least.max(u16::from(n)),
            BlockedBy::AtMost(n) => most = most.min(u16::from(n)),
            BlockedBy::Matching(_) | BlockedBy::OnlyMatching(_) | BlockedBy::GreaterPower => {}
        }
        false
    });
    (least, most)
}

/// Whether `visit` says yes of any [`Governed::BlockedBy`] restriction in force on `attacker`,
/// with the player and words its filter is read for. A restriction is the attacker's own
/// ([`combat_rules_on`]: its own static ability, an Aura's or Equipment's about it, or one a
/// resolved effect started), read for the attacker's controller; or a static ability of a
/// permanent or an emblem says it of the creatures a filter accepts, read for that permanent's
/// controller or the emblem's holder, as the Ring's "Your Ring-bearer ... can't be blocked by
/// creatures with greater power." is (see CR 114.4).
fn any_in_force<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
    of_kind: Rules,
    mut visit: impl FnMut(BlockedBy, Seat, &Words) -> bool,
) -> bool {
    let own = combat_rules_on(s, t, attacker).common(of_kind);
    if !own.is_empty() {
        let you = s.controller(attacker);
        let words = s.words_of(attacker);
        let by_own = own.iter().any(|id| {
            let Governed::BlockedBy { by, .. } = t.rule(id).what else {
                unreachable!("a rule of kind `BlockedBy`");
            };
            visit(by, you, &words)
        });
        if by_own {
            return true;
        }
    }
    // A permanent's own "this creature can't be blocked ..." is about it alone, and was
    // read above.
    let mut said = |id, you: Seat, words: &Words| {
        let Governed::BlockedBy {
            attackers: Objects::All { filter, .. },
            by,
        } = t.rule(id).what
        else {
            return false;
        };
        filter.matches(s, t, attacker, you, words) && visit(by, you, words)
    };
    let lost = s.any_abilities_lost();
    let by_permanent = s.permanents_with_derived().any(|(maker, d)| {
        object_rules(s, t, maker).common(of_kind).iter().any(|id| {
            (!lost || maker_of(s, t, maker, id).is_some())
                && own_condition_holds(s, t, maker, id)
                && said(id, d.controller, &s.words_of(maker))
        })
    });
    by_permanent
        || s.players().in_seat_order().any(|holder| {
            s.player(holder).emblems().iter().any(|&card| {
                let rules = crate::definition::Definition::<L>::of_card(card).rules(t);
                (rules.common(of_kind).iter()).any(|id| said(id, holder, &Words::NONE))
            })
        })
}
