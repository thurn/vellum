// Generated from the card store by `just card header`: notes go below the end marker.
//! Obscura Initiate {2}{U}
//! Creature — Bird Citizen, 2/2
//!
//! Flying
//! {1}{W/B}: This creature gains lifelink until end of turn.
// End of the generated card header.
// Provisional (unread 1a40945ba52f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObscuraInitiate
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{W/B}{1}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::LIFELINK)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
