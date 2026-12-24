// Generated from the card store by `just card header`: notes go below the end marker.
//! By Force {X}{R}
//! Sorcery
//!
//! Destroy X target artifacts.
// End of the generated card header.
// Provisional (unread 1b0166716abc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ByForce
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&destroy(target()))])
    .card();
