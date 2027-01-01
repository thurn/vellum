// Generated from the card store by `just card header`: notes go below the end marker.
//! Y'shtola Rhul {4}{U}{U}
//! Legendary Creature — Cat Druid, 3/5
//!
//! At the beginning of your end step, exile target creature you control, then return it to the
//! battlefield under its owner's control. Then if it's the first end step of the turn, there is an
//! additional end step after this step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YshtolaRhul
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&sequence(&[
                exile(target()),
                put_onto_battlefield(&PutOnto {
                    objects: those(),
                    under: None,
                    tapped: false,
                    linked: false,
                    attacking: None,
                    counters: &[],
                    changed: &[],
                    attacking_if: None,
                    counters_if: None,
                }),
                if_then(
                    Condition::FirstOfTurn(TurnStep::End),
                    &Effect::Turn(TurnEffect::AdditionalStep(TurnStep::End)),
                ),
            ])),
    ])
    .card();
