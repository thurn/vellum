// Generated from the card store by `just card header`: notes go below the end marker.
//! Contagion Engine {6}
//! Artifact
//!
//! When this artifact enters, put a -1/-1 counter on each creature target player controls.
//! {4}, {T}: Proliferate twice. (Choose any number of permanents and/or players, then give each
//! another counter of each kind already there. Then do it again.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ContagionEngine
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::player())
            .effect(&add_counters(
                permanents_controlled_by(&target_player(), Filter::Types(Types::CREATURE)),
                CounterKind::MinusOne,
                1,
            )),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .effect(&sequence(&[Effect::Proliferate, Effect::Proliferate])),
    ])
    .card();
