// Generated from the card store by `just card header`: notes go below the end marker.
//! Beacon of Unrest {3}{B}{B}
//! Sorcery
//!
//! Put target artifact or creature card from a graveyard onto the battlefield under your control.
//! Shuffle Beacon of Unrest into its owner's library.
// End of the generated card header.
// Provisional (unread 5c6387be6a78, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::BeaconOfUnrest
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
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
            shuffle_into(Players::OwnerOf(this()), this()),
        ]))])
    .card();
