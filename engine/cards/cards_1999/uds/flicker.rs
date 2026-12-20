// Generated from the card store by `just card header`: notes go below the end marker.
//! Flicker {1}{W}
//! Sorcery
//!
//! Exile target nontoken permanent, then return it to the battlefield under its owner's control.
// End of the generated card header.
// Phase draft d23cce8cabc6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::Flicker
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Token),
        ))
        .effect(&sequence(&[
            exile(target()),
            put_onto_battlefield(&PutOnto {
                objects: those(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: None,
            }),
        ]))])
    .card();
