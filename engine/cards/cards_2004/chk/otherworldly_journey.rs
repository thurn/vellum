// Generated from the card store by `just card header`: notes go below the end marker.
//! Otherworldly Journey {1}{W}
//! Instant — Arcane
//!
//! Exile target creature. At the beginning of the next end step, return that card to the
//! battlefield under its owner's control with a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread ece518aeb15a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::OtherworldlyJourney
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[exile(target()), delay_with(1, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &put_onto_battlefield(&PutOnto {
                objects: carried_object(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[(CounterKind::PlusOne, Amount::Fixed(1))],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ),
    ])
    .card();
