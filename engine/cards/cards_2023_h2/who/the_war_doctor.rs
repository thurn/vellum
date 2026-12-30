// Generated from the card store by `just card header`: notes go below the end marker.
//! The War Doctor {2}{R}{W}
//! Legendary Creature — Time Lord Doctor, 3/5
//!
//! Whenever one or more other permanents phase out and whenever one or more other cards are put
//! into exile from anywhere, put a time counter on The War Doctor.
//! Whenever The War Doctor attacks, it deals damage equal to the number of time counters on it to
//! any target. If a creature dealt damage this way would die this turn, exile it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.
//
// Wrong ruling (October 13, 2023): it says that the first ability won't trigger if The War Doctor
// phases out with other permanents. It does trigger, and does nothing (see CR 603.10b):
// "Abilities that trigger when a permanent phases out look back in time."

use crate::prelude::*;
use vellum_card::{SpecIx, Subject};

const OTHERS_EXILED: Trigger = Trigger::of(
    TriggerEvent::PutIntoExile {
        from: ZoneSet::NOT_EXILE,
    },
    Subject::Another(Filter::Any),
)
.batched();

pub static CARD: CardDef = Printed::TheWarDoctor
    .abilities(&[
        Ability::triggered(
            &Trigger::one_or_more_phase_out(Subject::Another(Filter::Any)).also(&OTHERS_EXILED),
        )
        .effect(&add_counters(this(), CounterKind::Time, 1)),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::Counters(Objects::This, CounterKind::Time),
                },
                exile_instead_if_dies_this_turn(Objects::Matching(&Objects::Those, creature())),
            ])),
    ])
    .card();
