// Generated from the card store by `just card header`: notes go below the end marker.
//! Lead Golem {5}
//! Artifact Creature — Golem, 3/5
//!
//! Whenever this creature attacks, it doesn't untap during its controller's next untap step.
// End of the generated card header.
// Provisional (unread 196697fab16b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeadGolem
    .abilities(&[whenever_attacks(&skip_next_untap(this()))])
    .card();
