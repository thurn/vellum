// Generated from the card store by `just card header`: notes go below the end marker.
//! Salvation Swan {3}{W}
//! Creature — Bird Cleric, 3/3
//!
//! Flash
//! Flying
//! Whenever this creature or another Bird you control enters, exile up to one target creature you
//! control without flying. Return it to the battlefield under its owner's control with a flying
//! counter on it at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

/// The delayed ability is ability 1. It carries the exiled object across the delay.
pub static CARD: CardDef = Printed::SalvationSwan
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            Subject::ThisOr(Filter::All(&[Filter::Subtype(Subtype::Bird), yours()])),
        ))
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[
                creature(),
                yours(),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]),
        ))
        .effect(&sequence(&[exile(target()), delay_with(1, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &put_onto_battlefield(&PutOnto {
                objects: carried_object(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[(CounterKind::Flying, Amount::Fixed(1))],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ),
    ])
    .card();
