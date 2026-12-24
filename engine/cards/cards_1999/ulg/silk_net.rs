// Generated from the card store by `just card header`: notes go below the end marker.
//! Silk Net {G}
//! Instant
//!
//! Target creature gets +1/+1 and gains reach until end of turn. (It can block creatures with
//! flying.)
// End of the generated card header.
// Provisional (unread e5391b1dc697, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilkNet
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::REACH),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
