// Generated from the card store by `just card header`: notes go below the end marker.
//! Sugar Rush {1}{B}
//! Instant
//!
//! Target creature gets +3/+0 until end of turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread a022734f2f7f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SugarRush
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(3, 0)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
