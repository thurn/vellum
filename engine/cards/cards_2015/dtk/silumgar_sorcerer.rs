// Generated from the card store by `just card header`: notes go below the end marker.
//! Silumgar Sorcerer {1}{U}{U}
//! Creature — Human Wizard Sorcerer, 2/1
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Flying
//! Exploit (When this creature enters, you may sacrifice a creature.)
//! When this creature exploits a creature, counter target creature spell.
// End of the generated card header.
// Provisional (unread be417ee35945, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilumgarSorcerer
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::exploit(),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Exploits,
                    vellum_card::Subject::This,
                )
            },
        )
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&counter(target())),
    ])
    .card();
