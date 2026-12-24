// Generated from the card store by `just card header`: notes go below the end marker.
//! Inherited Envelope {3}
//! Artifact
//!
//! When this artifact enters, the Ring tempts you.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread e93e227e79fb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InheritedEnvelope
    .abilities(&[
        when_enters(&ring_tempts(you())),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card()
    .creating(&[
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);
