// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Fury {G}
//! Instant
//!
//! Buyback {4} (You may pay an additional {4} as you cast this spell. If you do, put this card into
//! your hand as it resolves.)
//! Target creature gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft a42480b4696f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvishFury
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Buyback(mana("{4}"))])
    .card();
