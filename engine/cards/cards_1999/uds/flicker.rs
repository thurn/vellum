// Generated from the card store by `just card header`: notes go below the end marker.
//! Flicker {1}{W}
//! Sorcery
//!
//! Exile target nontoken permanent, then return it to the battlefield under its owner's control.
// End of the generated card header.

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
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ]))])
    .card();
