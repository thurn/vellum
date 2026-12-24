// Generated from the card store by `just card header`: notes go below the end marker.
//! Apes of Rath {2}{G}{G}
//! Creature — Ape, 5/4
//!
//! Whenever this creature attacks, it doesn't untap during its controller's next untap step.
// End of the generated card header.
// Provisional (unread 703dfec53bd4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ApesOfRath
    .abilities(&[whenever_attacks(&skip_next_untap(this()))])
    .card();
