// Generated from the card store by `just card header`: notes go below the end marker.
//! Pretender's Claim {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature becomes blocked, tap all lands defending player controls.
// End of the generated card header.
// Provisional (unread 0d4f9ebd76ae, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PretendersClaim
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::BecomesBlocked { by: None },
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&Effect::Tap(permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::DefendingPlayer),
        ])))),
    ])
    .card();
