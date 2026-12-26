// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Crusader {1}{B}{B}
//! Creature — Phyrexian Zombie Knight, 2/2
//!
//! First strike, protection from red and from white
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
// End of the generated card header.
// Provisional (unread 52f8e908c3ef, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianCrusader
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::INFECT))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::RED.union(Colors::WHITE),
        ))],
    })])
    .card();
