// Generated from the card store by `just card header`: notes go below the end marker.
//! Silhouette {1}{U}
//! Instant
//!
//! Choose target creature. If a spell or ability that targets that creature would cause a source to
//! deal damage to that creature this turn, prevent that damage.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Silhouette
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&prevent_damage_caused_by_targeting(target()))])
    .card();
