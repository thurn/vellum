// Generated from the card store by `just card header`: notes go below the end marker.
//! Locust Spray {B}
//! Instant
//!
//! Target creature gets -1/-1 until end of turn.
//! Cycling {B} ({B}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 7cc8def8827d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LocustSpray
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            )),
        Ability::cycling(mana("{B}")),
    ])
    .card();
