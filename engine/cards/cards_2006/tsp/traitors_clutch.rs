// Generated from the card store by `just card header`: notes go below the end marker.
//! Traitor's Clutch {4}{B}
//! Instant
//!
//! Target creature gets +1/+0, becomes black, and gains shadow until end of turn. (It can block or
//! be blocked by only creatures with shadow.)
//! Flashback {1}{B} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TraitorsClutch
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::SetColors(Colors::BLACK),
                Modification::AddKeywords(Keywords::SHADOW),
            ],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{B}"),
        parts: &[],
    }])
    .card();
