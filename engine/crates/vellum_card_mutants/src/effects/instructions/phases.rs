//! Changes to the sequence of phases added by an instruction.

use vellum_card::{Amount, Effect, TurnEffect, TurnPhase, TurnStep};

use super::super::super::operands;
use super::{Kind, leak, leak_slice};

/// The neighbours of [`TurnEffect::AdditionalStepPhases`]: another number of steps, or none.
pub(super) fn step_phases(
    step: TurnStep,
    amount: Amount,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    add(
        Kind::SequenceStep,
        "omit adding the steps".to_owned(),
        Effect::NOTHING,
    );
    for (name, amount) in operands::amounts(amount) {
        let changed = Effect::Turn(TurnEffect::AdditionalStepPhases(step, leak(amount)));
        add(Kind::Amount, name, changed);
    }
}

pub(super) fn neighbours(effect: &Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let (phases, only) = match *effect {
        Effect::Turn(TurnEffect::AdditionalPhases { phases, only, .. }) => (phases, only),
        Effect::Turn(TurnEffect::PhasesAfterSecondMain(phases)) => (phases, None),
        _ => unreachable!("an instruction that adds phases"),
    };
    let with = |phases, only| {
        if let Effect::Turn(TurnEffect::AdditionalPhases { after, .. }) = *effect {
            Effect::Turn(TurnEffect::AdditionalPhases {
                after,
                phases,
                only,
            })
        } else {
            Effect::Turn(TurnEffect::PhasesAfterSecondMain(phases))
        }
    };
    sequences(phases, &|phases| with(phases, only), add);
    let Some(rule) = only else {
        return;
    };
    add(
        Kind::SequenceStep,
        "omit the restriction on the added phase".to_owned(),
        with(phases, None),
    );
    for (kind, name, rule) in super::super::super::continuous::rules(rule) {
        add(
            kind,
            format!("added phase: {name}"),
            with(phases, Some(leak(rule))),
        );
    }
}

/// Neighbours of the phases an instruction adds: one of them left out, or two in the other order.
pub(super) fn sequences(
    phases: &'static [TurnPhase],
    with: &dyn Fn(&'static [TurnPhase]) -> Effect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    for (index, phase) in phases.iter().enumerate() {
        let mut changed = phases.to_vec();
        changed.remove(index);
        add(
            Kind::SequenceStep,
            format!("omit additional {phase:?} phase at {index}"),
            with(leak_slice(changed)),
        );
    }
    for (index, pair) in phases.windows(2).enumerate() {
        if pair[0] == pair[1] {
            continue;
        }
        let mut changed = phases.to_vec();
        changed.swap(index, index + 1);
        add(
            Kind::SequenceStep,
            format!("swap additional phases at {index} and {}", index + 1),
            with(leak_slice(changed)),
        );
    }
}
