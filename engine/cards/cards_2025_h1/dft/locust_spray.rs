// Generated from the card store by `just card header`: notes go below the end marker.
//! Locust Spray {B}
//! Instant
//!
//! Target creature gets -1/-1 until end of turn.
//! Cycling {B} ({B}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 7cc8def8827d, rulings, ui): `just set debt` says what is left to settle.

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
