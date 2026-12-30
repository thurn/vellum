// Generated from the card store by `just card header`: notes go below the end marker.
//! Wallop {1}{G}
//! Sorcery
//!
//! Destroy target blue or black creature with flying.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Wallop
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                creature(),
                Filter::AnyOf(&[Filter::Colors(Colors::BLUE), Filter::Colors(Colors::BLACK)]),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
