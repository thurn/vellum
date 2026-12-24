// Generated from the card store by `just card header`: notes go below the end marker.
//! Hooded Kavu {2}{R}
//! Creature — Kavu, 2/2
//!
//! {B}: This creature gains fear until end of turn. (It can't be blocked except by artifact
//! creatures and/or black creatures.)
// End of the generated card header.
// Provisional (unread 93ea24ce4f5e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HoodedKavu
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FEAR)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
