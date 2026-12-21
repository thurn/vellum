// Generated from the card store by `just card header`: notes go below the end marker.
//! Unbender Tine {2}{W}{U}
//! Artifact
//!
//! {T}: Untap another target permanent.
// End of the generated card header.
// Phase draft 4eff1db060be: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnbenderTine
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any).other())
        .effect(&Effect::Untap(target()))])
    .card();
