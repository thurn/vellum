// Generated from the card store by `just card header`: notes go below the end marker.
//! Vat Emergence {4}{B}
//! Sorcery
//!
//! Put target creature card from a graveyard onto the battlefield under your control. Proliferate.
//! (Choose any number of permanents and/or players, then give each another counter of each kind
//! already there.)
// End of the generated card header.
// Provisional (unread ec282f1cafff, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::VatEmergence
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            put_onto_battlefield(&PutOnto {
                objects: target(),
                under: Some(you()),
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
            Effect::Proliferate,
        ]))])
    .card();
