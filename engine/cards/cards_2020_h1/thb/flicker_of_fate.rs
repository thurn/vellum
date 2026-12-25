// Generated from the card store by `just card header`: notes go below the end marker.
//! Flicker of Fate {1}{W}
//! Instant
//!
//! Exile target creature or enchantment, then return it to the battlefield under its owner's
//! control.
// End of the generated card header.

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
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ]))])
    .card();
