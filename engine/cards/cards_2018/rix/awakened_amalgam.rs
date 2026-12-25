// Generated from the card store by `just card header`: notes go below the end marker.
//! Awakened Amalgam {4}
//! Artifact Creature — Golem, */*
//!
//! Awakened Amalgam's power and toughness are each equal to the number of differently named lands
//! you control.
// End of the generated card header.
// Provisional (unread 91de8122b4eb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AwakenedAmalgam
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Distinct(
                Quality::Name,
                &permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ])),
            ),
            &Amount::Distinct(
                Quality::Name,
                &permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ])),
            ),
        )],
    })])
    .card();
