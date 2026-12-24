// Generated from the card store by `just card header`: notes go below the end marker.
//! Eriette's Lullaby {1}{W}
//! Sorcery
//!
//! Destroy target tapped creature. You gain 2 life.
// End of the generated card header.
// Provisional (unread e1ed6033971d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EriettesLullaby
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
        ))
        .effect(&sequence(&[destroy(target()), gain_life(you(), 2)]))])
    .card();
