// Generated from the card store by `just card header`: notes go below the end marker.
//! Frog Butler {1}{G}
//! Creature — Frog Spirit, 1/1
//!
//! Deathtouch
//! {T}: Add one mana of any color.
//! {2}: This creature gains reach until end of turn.
// End of the generated card header.
// Provisional (unread ec8d0841d509, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrogButler
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::REACH)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
