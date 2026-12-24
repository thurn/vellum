// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Charge {R}
//! Sorcery
//!
//! Target creature gets +3/+0 and gains haste until end of turn.
//! Flashback {2}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread bad0e975c190, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecklessCharge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(3, 0),
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{2}{R}"),
        parts: &[],
    }])
    .card();
