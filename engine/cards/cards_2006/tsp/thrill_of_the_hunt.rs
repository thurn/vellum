// Generated from the card store by `just card header`: notes go below the end marker.
//! Thrill of the Hunt {G}
//! Instant
//!
//! Target creature gets +1/+2 until end of turn.
//! Flashback {W} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread 65483055f075, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThrillOfTheHunt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 2)],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{W}"),
        parts: &[],
    }])
    .card();
