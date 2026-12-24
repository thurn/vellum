// Generated from the card store by `just card header`: notes go below the end marker.
//! Dauthi Trapper {2}{B}
//! Creature — Dauthi Minion, 1/1
//!
//! {T}: Target creature gains shadow until end of turn. (It can block or be blocked by only
//! creatures with shadow.)
// End of the generated card header.
// Provisional (unread 79f7ed27c179, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DauthiTrapper
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::SHADOW)],
            Duration::EndOfTurn,
        ))])
    .card();
