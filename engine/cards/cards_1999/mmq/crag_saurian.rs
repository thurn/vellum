// Generated from the card store by `just card header`: notes go below the end marker.
//! Crag Saurian {R}{R}{R}
//! Creature — Lizard, 4/4
//!
//! Whenever a source deals damage to this creature, that source's controller gains control of this
//! creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CragSaurian
    .abilities(
        &[Ability::triggered(&Trigger::is_dealt_damage_by_each_source(
            vellum_card::Subject::This,
            false,
        ))
        .effect(&modify(
            this(),
            &[Modification::ControlBy(&Players::ControllerOf(
                Objects::TriggeredOn,
            ))],
            Duration::Indefinite,
        ))],
    )
    .card();
