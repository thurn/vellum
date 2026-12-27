// Generated from the card store by `just card header`: notes go below the end marker.
//! Luminous Wake {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature attacks or blocks, you gain 4 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BLOCKS: Trigger = Trigger::of(
    TriggerEvent::Blocks { what: None },
    vellum_card::Subject::AttachedTo,
);
pub static CARD: CardDef =
    Printed::LuminousWake
        .abilities(&[
            Ability::spell().target(&TargetSpec::creature()),
            Ability::triggered(
                &const {
                    Trigger::of(TriggerEvent::Attacks, vellum_card::Subject::AttachedTo)
                        .also(&BLOCKS)
                },
            )
            .effect(&gain_life(you(), 4)),
        ])
        .card();
