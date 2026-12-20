// Generated from the card store by `just card header`: notes go below the end marker.
//! Flicker of Fate {1}{W}
//! Instant
//!
//! Exile target creature or enchantment, then return it to the battlefield under its owner's
//! control.
// End of the generated card header.
// Phase draft 980610537b4e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::FlickerOfFate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ENCHANTMENT),
            ]),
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
