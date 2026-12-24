// Generated from the card store by `just card header`: notes go below the end marker.
//! Seething Anger {R}
//! Sorcery
//!
//! Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into
//! your hand as it resolves.)
//! Target creature gets +3/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 907a41c37149, rulings, ui): `just set debt` says what is left to settle.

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
