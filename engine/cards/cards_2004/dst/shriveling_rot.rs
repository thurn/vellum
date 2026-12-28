// Generated from the card store by `just card header`: notes go below the end marker.
//! Shriveling Rot {2}{B}{B}
//! Instant
//!
//! Choose one —
//! • Until end of turn, whenever a creature is dealt damage, destroy it.
//! • Until end of turn, whenever a creature dies, that creature's controller loses life equal to
//! its toughness.
//! Entwine {2}{B} (Choose both if you pay the entwine cost.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::ShrivelingRot
    .abilities(&[
        Ability::modal(&Modal::choose_one(&[
            Mode::new(&grant_trigger(1), &[]),
            Mode::new(&grant_trigger(2), &[]),
        ])),
        Ability::triggered(
            &Trigger::is_dealt_damage(Subject::A(creature()), false).until(Duration::EndOfTurn),
        )
        .effect(&destroy(Objects::TriggeredOn)),
        Ability::triggered(
            &Trigger::of(TriggerEvent::Dies, Subject::A(creature())).until(Duration::EndOfTurn),
        )
        .effect(&Effect::LoseLife {
            player: controller_of(that_card()),
            amount: Amount::Toughness(Objects::TriggeredOn),
        }),
    ])
    .casting(&[CastingOption::Entwine {
        cost: mana("{2}{B}"),
        parts: &[],
    }])
    .card();
