// Generated from the card store by `just card header`: notes go below the end marker.
//! Fractal Harness {X}{2}{G}
//! Artifact — Equipment
//!
//! When this Equipment enters, create a 0/0 green and blue Fractal creature token. Put X +1/+1
//! counters on it and attach this Equipment to it.
//! Whenever equipped creature attacks, double the number of +1/+1 counters on it.
//! Equip {2}
// End of the generated card header.
// Provisional (unread b9e0d55320a1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Fractal Harness
static FRACTAL: CardDef = Token::FractalToken.card();

pub static CARD: CardDef = Printed::FractalHarness
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &FRACTAL, 1),
            Effect::AddCounters {
                objects: those(),
                kind: CounterKind::PlusOne,
                count: Amount::X,
            },
            attach(this(), those()),
        ]))
        .joined(&[vellum_card::Join::Stop, vellum_card::Join::And]),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&double_counters(that_card(), CounterKind::PlusOne)),
        Ability::equip(mana("{2}")),
    ])
    .card()
    .creating(&[&FRACTAL]);
