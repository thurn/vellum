// Generated from the card store by `just card header`: notes go below the end marker.
//! Sip of Hemlock {4}{B}{B}
//! Sorcery
//!
//! Destroy target creature. Its controller loses 2 life.
// End of the generated card header.
// Provisional (unread e029575bcdcd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SipOfHemlock
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy(target()),
            lose_life(controller_of(target()), 2),
        ]))])
    .card();
