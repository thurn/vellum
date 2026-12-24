// Generated from the card store by `just card header`: notes go below the end marker.
//! Lose Hope {B}
//! Instant
//!
//! Target creature gets -1/-1 until end of turn. Scry 2. (Look at the top two cards of your
//! library, then put any number of them on the bottom and the rest on top in any order.)
// End of the generated card header.
// Provisional (unread 72cfff7f1f69, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoseHope
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            ),
            scry(you(), 2),
        ]))])
    .card();
