// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarinth Greatwurm {4}{R}{G}
//! Creature — Wurm, 7/6
//!
//! Trample
//! Whenever a land enters, create a tapped Powerstone token. (It's an artifact with "{T}: Add {C}.
//! This mana can't be spent to cast a nonartifact spell.")
// End of the generated card header.
// Provisional (unread 1ed1109f024c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

pub static CARD: CardDef = Printed::SarinthGreatwurm
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Enters,
                vellum_card::Subject::A(Filter::Types(Types::LAND)),
            )
        },
    )
    .effect(&create_tapped_tokens(you(), &POWERSTONE, 1))])
    .card()
    .creating(&[&POWERSTONE]);
