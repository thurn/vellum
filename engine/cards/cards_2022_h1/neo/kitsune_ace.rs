// Generated from the card store by `just card header`: notes go below the end marker.
//! Kitsune Ace {1}{W}
//! Creature — Fox Pilot, 2/2
//!
//! Whenever a Vehicle you control attacks, choose one —
//! • That Vehicle gains first strike until end of turn.
//! • Untap this creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const VEHICLE_ATTACKS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Vehicle),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::KitsuneAce
    .abilities(&[
        Ability::triggered(&VEHICLE_ATTACKS).choosing(&Modal::choose_one(&[
            Mode::new(
                &modify(
                    Objects::TriggeredOn,
                    &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                    Duration::EndOfTurn,
                ),
                &[],
            ),
            Mode::new(&Effect::Untap(this()), &[]),
        ])),
    ])
    .card();
