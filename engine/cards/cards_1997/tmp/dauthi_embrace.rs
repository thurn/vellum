// Generated from the card store by `just card header`: notes go below the end marker.
//! Dauthi Embrace {2}{B}
//! Enchantment
//!
//! {B}{B}: Target creature gains shadow until end of turn. (It can block or be blocked by only
//! creatures with shadow.)
// End of the generated card header.
// Phase draft db0290f408a0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DauthiEmbrace
    .abilities(&[Ability::activated(Cost::mana(mana("{B}{B}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::SHADOW)],
            Duration::EndOfTurn,
        ))])
    .card();
