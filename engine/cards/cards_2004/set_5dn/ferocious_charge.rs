// Generated from the card store by `just card header`: notes go below the end marker.
//! Ferocious Charge {2}{G}
//! Instant
//!
//! Target creature gets +4/+4 until end of turn. Scry 2. (Look at the top two cards of your
//! library, then put any number of them on the bottom and the rest on top in any order.)
// End of the generated card header.
// Provisional (unread 4f850f99c458, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FerociousCharge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(4, 4)],
                Duration::EndOfTurn,
            ),
            scry(you(), 2),
        ]))])
    .card();
