// Generated from the card store by `just card header`: notes go below the end marker.
//! Illumination {W}{W}
//! Instant
//!
//! Counter target artifact or enchantment spell. Its controller gains life equal to its mana value.
// End of the generated card header.
// Provisional (unread 361a1f2e8f5a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Illumination
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&sequence(&[
            counter(target()),
            Effect::GainLife {
                player: controller_of(target()),
                amount: Amount::ManaValue(Objects::Target(SpecIx::new(0))),
            },
        ]))])
    .card();
