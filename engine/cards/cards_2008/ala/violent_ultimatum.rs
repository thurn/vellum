// Generated from the card store by `just card header`: notes go below the end marker.
//! Violent Ultimatum {B}{B}{R}{R}{R}{G}{G}
//! Sorcery
//!
//! Destroy three target permanents.
// End of the generated card header.
// Provisional (unread acab5952f89b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViolentUltimatum
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(3, TargetKind::Permanent, Filter::Any))
        .effect(&destroy(target()))])
    .card();
