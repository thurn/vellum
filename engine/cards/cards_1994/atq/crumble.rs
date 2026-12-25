// Generated from the card store by `just card header`: notes go below the end marker.
//! Crumble {G}
//! Instant
//!
//! Destroy target artifact. It can't be regenerated. That artifact's controller gains life equal to
//! its mana value.
// End of the generated card header.
// Provisional (unread 8f06e0f4f9b3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Crumble
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&sequence(&[
            destroy_without_regeneration(target()),
            Effect::GainLife {
                player: controller_of(target()),
                amount: Amount::ManaValue(Objects::Target(SpecIx::new(0))),
            },
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Artifact)),
        (2, Reference::It),
    ])])
    .card();
