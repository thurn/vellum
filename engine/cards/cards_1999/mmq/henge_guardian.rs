// Generated from the card store by `just card header`: notes go below the end marker.
//! Henge Guardian {5}
//! Artifact Creature — Dragon Wurm, 3/4
//!
//! {2}: This creature gains trample until end of turn.
// End of the generated card header.
// Provisional (unread 752343b5ef47, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HengeGuardian
    .abilities(
        &[Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
