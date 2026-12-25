//! Changes to the sequence of phases added by an instruction.

use vellum_card::{Amount, Effect, TurnStep};

use super::super::super::operands;
use super::{Kind, leak, leak_slice};

/// The neighbours of [`Effect::AdditionalStepPhases`]: another number of steps, or none.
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
        let changed = Effect::AdditionalStepPhases(step, leak(amount));
        add(Kind::Amount, name, changed);
    }
}

pub(super) fn neighbours(effect: &Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let &Effect::AdditionalPhases {
        after,
        phases,
        only,
    } = effect
    else {
        unreachable!("an instruction that adds phases");
    };
    for (index, phase) in phases.iter().enumerate() {
        let mut changed = phases.to_vec();
        changed.remove(index);
        add(
            Kind::SequenceStep,
            format!("omit additional {phase:?} phase at {index}"),
            Effect::AdditionalPhases {
                after,
                phases: leak_slice(changed),
                only,
            },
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
            Effect::AdditionalPhases {
                after,
                phases: leak_slice(changed),
                only,
            },
        );
    }
    let Some(rule) = only else {
        return;
    };
    add(
        Kind::SequenceStep,
        "omit the restriction on the added phase".to_owned(),
        Effect::AdditionalPhases {
            after,
            phases,
            only: None,
        },
    );
    for (kind, name, rule) in super::super::super::continuous::rules(rule) {
        add(
            kind,
            format!("added phase: {name}"),
            Effect::AdditionalPhases {
                after,
                phases,
                only: Some(leak(rule)),
            },
        );
    }
}
