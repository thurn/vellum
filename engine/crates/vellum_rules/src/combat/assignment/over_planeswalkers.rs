//! Trample over planeswalkers ([CR 702.19c]): damage past the loyalty of the planeswalker a
//! creature attacks, which goes to that planeswalker's controller.
//!
//! Only a game with a card that has or gives it
//! ([`Capability::TrampleOverPlaneswalkers`]) reads anything here.
//!
//! Implements: CR 702.19c, CR 702.19e
//!
//! [CR 702.19c]: https://yawgatog.com/resources/magic-rules/#R70219c

use vellum_kernel::Number as _;
use vellum_kernel::stacks::TokenMultiplicity as _;

use super::{Assignment, assigner, attacked, lethal_damage};
use crate::card::Keywords;
use crate::combat::{blockers_of, has};
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::replacement::event::Recipient;
use crate::state::{AttackTarget, CounterKind, State};
use crate::table::{Capability, GameTable};

/// Whether the attacker in `slot` assigns what is left, once its blockers are assigned lethal
/// damage, past them: it has trample or trample over planeswalkers, which works the same way
/// whatever it attacks ([CR 702.19c]): "The controller of a creature with trample over planeswalkers
/// assigns that creature’s combat damage as described in rule 702.19b, with one exception. If that
/// creature is attacking a planeswalker, after lethal damage is assigned to all blocking creatures
/// and damage at least equal to the loyalty of the planeswalker the creature is attacking is
/// assigned to that planeswalker, further excess damage may be assigned as the attacking
/// creature’s controller chooses among those blocking creatures, that planeswalker, and that
/// planeswalker’s controller."
///
/// [CR 702.19c]: https://yawgatog.com/resources/magic-rules/#R70219c
#[inline]
pub(super) fn tramples<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    has(s, slot, Keywords::TRAMPLE)
        || (t.can(Capability::TrampleOverPlaneswalkers)
            && has(s, slot, Keywords::TRAMPLE_OVER_PLANESWALKERS))
}

/// What the attacker in `source` assigns the damage to that it assigns no blocker: what it
/// attacks ([`attacked`]), or the player whose planeswalker it attacked if it has trample over
/// planeswalkers ([CR 702.19e]): "If a creature with trample over planeswalkers is attacking a
/// planeswalker and that planeswalker is removed from combat, the creature’s damage may be
/// assigned to the defending player once all blocking creatures have been dealt lethal damage or,
/// if there are no blocking creatures when damage is assigned, all its damage is assigned to the
/// defending player."
///
/// [CR 702.19e]: https://yawgatog.com/resources/magic-rules/#R70219e
#[inline]
pub(super) fn past_blockers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: L::Slot,
) -> Option<Recipient<L>> {
    let target = s.object(source).attack_target()?;
    if let AttackTarget::RemovedPlaneswalker(player) = target
        && t.can(Capability::TrampleOverPlaneswalkers)
        && has(s, source, Keywords::TRAMPLE_OVER_PLANESWALKERS)
    {
        // Recorded while the layer results were stale, it may be who controlled the planeswalker
        // before another player took it ([`AttackTarget::RemovedPlaneswalker`]).
        let defending = s.defending_players();
        let player = (Some(player).filter(|&p| defending.contains(p))).or(defending.sole())?;
        return attacked(s, AttackTarget::Player(player));
    }
    attacked(s, target)
}

/// Moves to each planeswalker's controller what the creatures with trample over planeswalkers
/// that attack it assign it beyond its loyalty, from `assigned`, the damage of the step as though
/// it all went to the planeswalker. "When checking for assigned damage equal to a planeswalker’s
/// loyalty, take into account damage from other creatures that’s being assigned during the same
/// combat damage step" ([CR 702.19c]), so one with 7 loyalty that a 2/2 attacks too needs 5 of
/// this creature's. Deathtouch makes no less of it enough, as it is about creatures alone (see
/// CR 702.2c).
///
/// Of the controller's choices only the most to the player is offered, as trample's division
/// offers the most to what the creature attacks ([`super::divide_among`]). Where a creature with
/// banding blocks it, the defending player assigns the damage instead (see CR 702.22j) and leaves
/// it all on the planeswalker.
///
/// [CR 702.19c]: https://yawgatog.com/resources/magic-rules/#R70219c
#[cold]
#[inline(never)]
pub(super) fn spill<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    assigned: &mut impl Queue<Assignment<L>>,
) -> Result<(), Full> {
    for i in 0..assigned.len() {
        let share = assigned.as_slice()[i];
        let source = share.source.slot;
        let Some(AttackTarget::Planeswalker(walker)) = s.object(source).attack_target() else {
            continue;
        };
        let to = Some(Recipient::Permanent(s.object_ref(walker)));
        if share.to != to
            || !has(s, source, Keywords::TRAMPLE_OVER_PLANESWALKERS)
            || assigner(s, t, source) != s.controller(source)
        {
            continue;
        }
        // A planeswalker that is also a creature may block the creature that attacks it. It then
        // has a share as a blocker, and another as what is attacked only once every blocker is
        // assigned lethal damage. It takes the greater of its loyalty and lethal damage.
        let mut needed = s.counters_of(walker, CounterKind::Loyalty).to_i64();
        if blockers_of(s, source).contains(walker) {
            let shares = assigned
                .iter()
                .filter(|a| a.source == share.source && a.to == to);
            if shares.count() < 2 {
                continue;
            }
            let deathtouch = has(s, source, Keywords::DEATHTOUCH);
            needed = needed.max(lethal_damage(s, t, walker, deathtouch).to_i64());
        }
        // A share is what each creature of a stack of tokens assigns.
        let creatures = |a: &Assignment<L>| i64::try_from(a.source_mult.get()).unwrap_or(i64::MAX);
        let total = (assigned.iter().filter(|a| a.to == to)).fold(0_i64, |total, a| {
            total.saturating_add(a.amount.to_i64().saturating_mul(creatures(a)))
        });
        let excess = ((total - needed) / creatures(&share)).min(share.amount.to_i64());
        if excess <= 0 {
            continue;
        }
        let excess = L::Count::try_from_i64(excess).expect("no more than a share");
        assigned.as_mut_slice()[i].amount -= excess;
        assigned.push(Assignment {
            to: Some(Recipient::Player(s.controller(walker))),
            amount: excess,
            ..share
        })?;
    }
    Ok(())
}
