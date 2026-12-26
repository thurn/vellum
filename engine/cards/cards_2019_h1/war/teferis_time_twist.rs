// Generated from the card store by `just card header`: notes go below the end marker.
//! Teferi's Time Twist {1}{U}
//! Instant
//!
//! Exile target permanent you control. Return that card to the battlefield under its owner's
//! control at the beginning of the next end step. If it enters as a creature, it enters with an
//! additional +1/+1 counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TeferisTimeTwist
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(yours()))
            .effect(&sequence(&[exile(target()), delay_with(1, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &put_onto_battlefield(&PutOnto {
                objects: carried_object(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                attacking_if: None,
                counters_if: Some(Types::CREATURE),
                counters: &[(CounterKind::PlusOne, Amount::Fixed(1))],
                changed: &[],
            }),
        ),
    ])
    .card();
