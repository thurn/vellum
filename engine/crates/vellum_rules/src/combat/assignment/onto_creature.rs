//! All of an unblocked attacker's combat damage assigned to a creature of the defending player
//! ([`Assigns::ToOneDefendingCreature`]): Cunning Giant.
//!
//! Implements: none. The combat damage module declares the rules of assigning it.

use vellum_card::{Assigns, Governed};
use vellum_kernel::Number as _;
use vellum_kernel::stacks::TokenMultiplicity as _;

use super::{assigned, assigner, assigns_now, freely};
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose};
use crate::continuous::combat_rules::any_rule_in_force;
use crate::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::replacement::event::Sink;
use crate::state::{AttackTarget, LethalAssignment, RuleKind, State};
use crate::table::GameTable;
use crate::zones::tokens::stack;

/// Whether `what` lets a creature's damage be assigned to a defending creature.
pub(super) fn says(what: Governed) -> bool {
    matches!(
        what,
        Governed::AssignsCombatDamage {
            by: Assigns::ToOneDefendingCreature,
            ..
        }
    )
}

/// Asks whoever assigns the damage of each unblocked attacker that may assign it to a creature
/// which one, and records the answer in `picks`. "Defending player" is the one this attacker
/// attacks, or whose planeswalker or battle it attacks. With no creature there, or where the
/// attacker assigns no damage, since it attacks nothing any more ([CR 510.1b]), nothing is asked.
/// Nothing is targeted, so a creature with protection may be chosen.
///
/// [CR 510.1b]: https://yawgatog.com/resources/magic-rules/#R5101b
#[cold]
#[inline(never)]
pub(super) fn ask<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    picks: &mut L::Queue<LethalAssignment<L>, 32>,
) -> Result<(), Full> {
    let of_kind = t.rules_of(RuleKind::AssignsCombatDamage);
    let attackers: Bitboard<L::Slot> = (s.battlefield().iter().copied())
        .filter(|&slot| {
            let object = s.object(slot);
            object.is_attacking()
                && !object.is_blocked()
                && assigns_now(s, slot)
                && !assigned(s, t, slot).is_zero()
                && !matches!(
                    object.attack_target(),
                    None | Some(AttackTarget::Removed | AttackTarget::RemovedPlaneswalker(_))
                )
                && any_rule_in_force(s, t, slot, of_kind, &mut |id, _, _| says(t.rule(id).what))
        })
        .collect();
    // By place: a creature chosen out of a stack of tokens is split from it, which adds one.
    for place in 0..s.battlefield().len() {
        let source = s.battlefield()[place];
        if !attackers.contains(source) {
            continue;
        }
        // Identical tokens each choose for themselves, so a stack of them comes apart first.
        while L::Multiplicity::SUPPORTED && s.multiplicity(source) > 1 {
            let one = stack::split_one(s, sink, source)?;
            ask_one(s, t, sink, one, picks)?;
        }
        ask_one(s, t, sink, source, picks)?;
    }
    Ok(())
}

/// Asks about the one creature in `source`, and records a creature chosen.
fn ask_one<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    source: L::Slot,
    picks: &mut L::Queue<LethalAssignment<L>, 32>,
) -> Result<(), Full> {
    let creatures = freely::recipients(s, source);
    if creatures.is_empty() {
        return Ok(());
    }
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    options.push(Opt::Done)?;
    // Identical creatures are one answer, but one that an attacker has chosen is no longer like
    // its twin, so that the next attacker may choose either.
    let picked = creatures.filter(|slot| picks.iter().any(|pick| pick.target == slot));
    let untouched = creatures.filter(|slot| !picked.contains(slot));
    for offered in [collapse(s, untouched), picked] {
        Candidates::<L>::extend_options(&mut options, offered, |out, slot| {
            out.push(Opt::Object(slot))
        })?;
    }
    let d = Decision::options(
        assigner(s, t, source),
        DecisionKind::ChooseUpTo,
        options,
        Prompt::new(Purpose::AssignToDefender).most(1),
    )
    .about(Bitboard::single(source));
    let answer = crate::replacement::answer(s, sink, &d)?;
    if let Some(Opt::Object(slot)) = d.candidates.option(answer) {
        let target = stack::split_one(s, sink, slot)?;
        picks.push(LethalAssignment { source, target })?;
    }
    Ok(())
}

/// The creature that [`ask`] put the damage of `source` onto, if any. An unblocked attacker has
/// no other pick that names something else than itself.
#[inline]
pub(super) fn chosen<L: Layout>(source: L::Slot, picks: &[LethalAssignment<L>]) -> Option<L::Slot> {
    (picks.iter())
        .find(|pick| pick.source == source && pick.target != source)
        .map(|pick| pick.target)
}
