// Generated from the card store by `just card header`: notes go below the end marker.
//! Cephalopod Sentry {2}{W}{U}
//! Artifact Creature — Phyrexian Squid, */5
//!
//! Flying
//! Cephalopod Sentry's power is equal to the number of artifacts you control.
// End of the generated card header.
// Phase draft 36fb5b2457a8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CephalopodSentry
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[power_is(&Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ]))))],
    })])
    .card();
