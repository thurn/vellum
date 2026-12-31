//! Combat damage divided among the defending player and any number of creatures they control
//! ([`Assigns::DividedAmongDefendingAndCreatures`]), whatever blocks the creature or whether
//! anything does: Butcher Orgg.
//!
//! Implements: none. The combat damage module declares the rules of assigning it.

use vellum_card::{Assigns, Governed, Types};
use vellum_kernel::Number as _;

use super::{assigned, assigner, assigns_now};
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose};
use crate::combat::blockers_of;
use crate::continuous::combat_rules::any_rule_in_force;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::replacement::event::Sink;
use crate::state::{AttackTarget, DamageShare, RuleKind, State};
use crate::table::GameTable;

/// Whether `what` lets a creature's controller divide its combat damage freely.
pub(super) fn says(what: Governed) -> bool {
    matches!(
        what,
        Governed::AssignsCombatDamage {
            by: Assigns::DividedAmongDefendingAndCreatures,
            ..
        }
    )
}

/// Asks whoever assigns the damage of each attacker that may divide it freely whether it does,
/// and gives those that do. An attacker in `unblocked`, which assigns its damage as though it
/// weren't blocked, isn't asked.
///
/// Butcher Orgg's rulings: "You can use the ability to divide damage even if it is not blocked",
/// and one that is blocked by nothing any more can't use it, since it deals no combat damage
/// ([CR 510.1c]): "If no creatures are currently blocking it (if, for example, they were destroyed
/// or removed from combat), it assigns no combat damage." An unblocked creature that attacks a
/// player without creatures isn't asked, since all its damage goes to that player either way.
///
/// [CR 510.1c]: https://yawgatog.com/resources/magic-rules/#R5101c
#[cold]
#[inline(never)]
pub(super) fn ask<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    unblocked: Bitboard<L::Slot>,
) -> Result<Bitboard<L::Slot>, Full> {
    let mut chosen = Bitboard::EMPTY;
    let of_kind = t.rules_of(RuleKind::AssignsCombatDamage);
    for &slot in s.battlefield() {
        let object = s.object(slot);
        if !object.is_attacking()
            || unblocked.contains(slot)
            || !assigns_now(s, slot)
            || assigned(s, t, slot).is_zero()
            || object.is_blocked() && blockers_of(s, slot).is_empty()
            || s.defending_player(slot).is_none()
            || matches!(object.attack_target(), Some(AttackTarget::Player(_)))
                && recipients(s, slot).is_empty()
            || !any_rule_in_force(s, t, slot, of_kind, &mut |id, _, _| says(t.rule(id).what))
        {
            continue;
        }
        let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
        options.push(Opt::Yes)?;
        options.push(Opt::No)?;
        let d = Decision::options(
            assigner(s, t, slot),
            DecisionKind::YesNo,
            options,
            Prompt::new(Purpose::AssignDivided),
        )
        .about(Bitboard::single(slot));
        let answer = crate::replacement::answer(s, sink, &d)?;
        if d.candidates.option(answer) == Some(Opt::Yes) {
            chosen.insert(slot);
        }
    }
    Ok(chosen)
}

/// The creatures that the player the attacker in `source` attacks controls.
pub(super) fn recipients<L: Layout>(s: &State<L>, source: L::Slot) -> Bitboard<L::Slot> {
    let Some(defender) = s.defending_player(source) else {
        return Bitboard::EMPTY;
    };
    (s.battlefield().iter().copied())
        .filter(|&slot| {
            s.controller(slot) == defender && s.derived(slot).types.contains(Types::CREATURE)
        })
        .collect()
}

/// The share that says that the damage of `source` is divided freely.
pub(super) fn mark<L: Layout>(source: L::Slot) -> DamageShare<L> {
    DamageShare {
        source,
        target: None,
        amount: L::Count::ZERO,
    }
}

/// Whether `share` is a [`mark`], which assigns no damage.
pub(super) fn is_mark<L: Layout>(share: &DamageShare<L>) -> bool {
    share.amount.is_zero()
}

/// Whether the damage of `source` is divided freely, as `shares` say.
pub(super) fn divides<L: Layout>(shares: &[DamageShare<L>], source: L::Slot) -> bool {
    (shares.iter()).any(|share| share.source == source && is_mark(share))
}

/// The creatures `source` may assign combat damage to: those it blocks or is blocked by, or any
/// the defending player controls where its damage is divided freely.
pub(super) fn among<L: Layout>(
    s: &State<L>,
    shares: &[DamageShare<L>],
    source: L::Slot,
) -> Bitboard<L::Slot> {
    if divides(shares, source) {
        recipients(s, source)
    } else {
        super::recipients(s, source)
    }
}
