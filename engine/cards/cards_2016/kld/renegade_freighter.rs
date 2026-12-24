// Generated from the card store by `just card header`: notes go below the end marker.
//! Renegade Freighter {3}
//! Artifact — Vehicle, 4/3
//!
//! Whenever this Vehicle attacks, it gets +1/+1 and gains trample until end of turn.
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread 168b236a1b2b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RenegadeFreighter
    .abilities(&[
        whenever_attacks(&modify(
            this(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
        Ability::crew(2),
    ])
    .card();
