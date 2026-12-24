// Generated from the card store by `just card header`: notes go below the end marker.
//! Orb of Dreams {3}
//! Artifact
//!
//! Permanents enter tapped.
// End of the generated card header.
// Provisional (unread 3e834e76f715, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrbOfDreams
    .abilities(&[Ability::replacing(&Replacement::enter_tapped(&Filter::Any))])
    .card();
