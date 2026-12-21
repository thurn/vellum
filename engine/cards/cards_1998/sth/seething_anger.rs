// Generated from the card store by `just card header`: notes go below the end marker.
//! Seething Anger {R}
//! Sorcery
//!
//! Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into
//! your hand as it resolves.)
//! Target creature gets +3/+0 until end of turn.
// End of the generated card header.
// Phase draft 907a41c37149: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeethingAnger
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(3, 0)],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Buyback(mana("{3}"))])
    .card();
