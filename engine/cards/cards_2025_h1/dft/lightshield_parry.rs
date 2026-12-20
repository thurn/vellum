// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightshield Parry {W}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 69863dcd5f6e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightshieldParry
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
        Ability::cycling(mana("{2}")),
    ])
    .card();
