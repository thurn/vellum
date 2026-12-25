// Generated from the card store by `just card header`: notes go below the end marker.
//! Restore {1}{G}
//! Sorcery
//!
//! Put target land card from a graveyard onto the battlefield under your control.
// End of the generated card header.
// Provisional (unread 0c3101ec0136, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::Restore
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Types(Types::LAND),
        ))
        .effect(&put_onto_battlefield(&PutOnto {
            objects: target(),
            under: Some(you()),
            tapped: false,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }))])
    .card();
