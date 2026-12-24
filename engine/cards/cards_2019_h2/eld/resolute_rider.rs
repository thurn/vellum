// Generated from the card store by `just card header`: notes go below the end marker.
//! Resolute Rider {W/B}{W/B}{W/B}{W/B}
//! Creature — Human Knight, 4/2
//!
//! {W/B}{W/B}: This creature gains lifelink until end of turn.
//! {W/B}{W/B}{W/B}: This creature gains indestructible until end of turn. (Damage and effects that
//! say "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (unread 60bd556df0e1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ResoluteRider
    .abilities(&[
        Ability::activated(Cost::mana(mana("{W/B}{W/B}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::LIFELINK)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{W/B}{W/B}{W/B}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
