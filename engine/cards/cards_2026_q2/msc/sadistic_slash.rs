// Generated from the card store by `just card header`: notes go below the end marker.
//! Sadistic Slash {3}{B}
//! Instant
//!
//! Target creature gets -5/-5 until end of turn.
//! Mayhem {1}{B} (You may cast this card from your graveyard for {1}{B} if you discarded it this
//! turn.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SadisticSlash
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-5, -5)],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::keyed(CostKeyword::Mayhem, mana("{1}{B}"))])
    .card();
