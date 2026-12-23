// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Nation Engineer {2}{B}
//! Creature — Human Artificer, 2/3
//!
//! Raid — At the beginning of your end step, if you attacked this turn, put a +1/+1 counter on
//! another target creature or Vehicle you control.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireNationEngineer
    .abilities(&[Ability::triggered(&Trigger::step(TurnStep::End, you()))
        .only_if(&Condition::AttackedThisTurn(you()))
        .target(
            &TargetSpec::permanent(Filter::All(&[
                Filter::AnyOf(&[creature(), Filter::Subtype(Subtype::Vehicle)]),
                yours(),
            ]))
            .other(),
        )
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
