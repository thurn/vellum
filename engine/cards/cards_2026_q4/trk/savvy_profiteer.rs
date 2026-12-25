// Generated from the card store by `just card header`: notes go below the end marker.
//! Savvy Profiteer {1}{R}
//! Creature — Ferengi Rogue, 2/1
//!
//! {T}: Add {R}.
//! {3}, {T}: Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one
//! mana of any color.")
// End of the generated card header.
// Provisional (unread 46b0deb6468a, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::SavvyProfiteer
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &TREASURE,
            1,
        )),
    ])
    .card()
    .creating(&[&TREASURE]);
