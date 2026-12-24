// Generated from the card store by `just card header`: notes go below the end marker.
//! Dukhara Peafowl {4}
//! Artifact Creature — Bird, 2/4
//!
//! {U}: This creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread d4497c725746, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DukharaPeafowl
    .abilities(
        &[Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
