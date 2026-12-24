// Generated from the card store by `just card header`: notes go below the end marker.
//! Condemn {W}
//! Instant
//!
//! Put target attacking creature on the bottom of its owner's library. Its controller gains life
//! equal to its toughness.
// End of the generated card header.
// Provisional (unread fedd6425446d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Condemn
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&sequence(&[
            put_into_library(target(), LibraryPosition::Bottom),
            Effect::GainLife {
                player: controller_of(target()),
                amount: Amount::Toughness(Objects::Target(SpecIx::new(0))),
            },
        ]))])
    .card();
