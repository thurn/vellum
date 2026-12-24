// Generated from the card store by `just card header`: notes go below the end marker.
//! Darkblast {B}
//! Instant
//!
//! Target creature gets -1/-1 until end of turn.
//! Dredge 3 (If you would draw a card, you may mill three cards instead. If you do, return this
//! card from your graveyard to your hand.)
// End of the generated card header.
// Provisional (unread 53042c98cc33, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Darkblast
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            )),
        Ability::replacing(&Replacement::dredge(3)),
    ])
    .card();
