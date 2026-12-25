// Generated from the card store by `just card header`: notes go below the end marker.
//! Extra Arms {4}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature attacks, it deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread 0e932a10c7e2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::ExtraArms
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .target(&TargetSpec::any_target())
        .effect(&damage_from(
            that_card(),
            &Recipients::target(SpecIx::new(0)),
            Amount::Fixed(2),
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
