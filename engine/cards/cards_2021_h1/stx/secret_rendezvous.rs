// Generated from the card store by `just card header`: notes go below the end marker.
//! Secret Rendezvous {1}{W}{W}
//! Sorcery
//!
//! You and target opponent each draw three cards.
// End of the generated card header.
// Provisional (unread bdaf73134e79, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SecretRendezvous
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[draw(you(), 3), draw(target_player(), 3)]))])
    .card();
