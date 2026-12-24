// Generated from the card store by `just card header`: notes go below the end marker.
//! Loathsome Curator {4}{B}
//! Creature — Gorgon Wizard, 5/4
//!
//! Exploit (When this creature enters, you may sacrifice a creature.)
//! Menace
//! When this creature exploits a creature, destroy target creature you don't control with mana
//! value 3 or less.
// End of the generated card header.
// Provisional (unread c3cfdf6ac021, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoathsomeCurator
    .keywords(Keywords::MENACE)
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
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Whose(&Players::You)),
                mana_value_at_most(3),
            ]),
        ))
        .effect(&destroy(target())),
    ])
    .card();
