// Generated from the card store by `just card header`: notes go below the end marker.
//! Battered Golem {3}
//! Artifact Creature — Golem, 3/2
//!
//! This creature doesn't untap during your untap step.
//! Whenever an artifact enters, you may untap this creature.
// End of the generated card header.
// Provisional (unread 1a5cf91a45b2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BatteredGolem
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Enters,
                    vellum_card::Subject::A(Filter::Types(Types::ARTIFACT)),
                )
            },
        )
        .effect(&may(you(), &Effect::Untap(this()))),
    ])
    .card();
