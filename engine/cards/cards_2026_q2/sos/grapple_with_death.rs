// Generated from the card store by `just card header`: notes go below the end marker.
//! Grapple with Death {1}{B}{G}
//! Sorcery
//!
//! Destroy target artifact or creature. You gain 1 life.
// End of the generated card header.
// Provisional (unread 41451e2c78fc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrappleWithDeath
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&sequence(&[destroy(target()), gain_life(you(), 1)]))])
    .card();
