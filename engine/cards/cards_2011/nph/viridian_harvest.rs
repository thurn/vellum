// Generated from the card store by `just card header`: notes go below the end marker.
//! Viridian Harvest {G}
//! Enchantment — Aura
//!
//! Enchant artifact
//! When enchanted artifact is put into a graveyard, you gain 6 life.
// End of the generated card header.
// Provisional (unread 9bd449a5b64f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViridianHarvest
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::ARTIFACT))),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&gain_life(you(), 6)),
    ])
    .card();
