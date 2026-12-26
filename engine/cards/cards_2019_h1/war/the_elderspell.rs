// Generated from the card store by `just card header`: notes go below the end marker.
//! The Elderspell {B}{B}
//! Sorcery
//!
//! Destroy any number of target planeswalkers. Choose a planeswalker you control. Put two loyalty
//! counters on it for each planeswalker destroyed this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheElderspell
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            u8::MAX,
            TargetKind::Permanent,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&sequence(&[
            destroy(target()),
            choose(
                you(),
                permanents(Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Whose(&Players::You),
                ])),
                Prompt::new(Purpose::PutCounterOn).most(1),
            ),
            Effect::AddCounters {
                objects: those(),
                kind: CounterKind::Loyalty,
                count: Amount::Times(2, &Amount::DestroyedThisWay),
            },
        ]))])
    .card();
