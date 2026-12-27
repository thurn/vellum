// Generated from the card store by `just card header`: notes go below the end marker.
//! Contaminated Bond {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature (Target a creature as you cast this. This card enters attached to that
//! creature.)
//! Whenever enchanted creature attacks or blocks, its controller loses 3 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LOSE: Effect = lose_life(controller_of(Objects::AttachedTo), 3);

pub static CARD: CardDef = Printed::ContaminatedBond
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &Trigger::of(TriggerEvent::Attacks, vellum_card::Subject::AttachedTo).also(
                &Trigger::of(
                    TriggerEvent::Blocks { what: None },
                    vellum_card::Subject::AttachedTo,
                ),
            ),
        )
        .effect(&LOSE),
    ])
    .card();
