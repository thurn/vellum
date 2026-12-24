// Generated from the card store by `just card header`: notes go below the end marker.
//! Narnam Cobra {2}
//! Artifact Creature — Snake, 2/1
//!
//! {G}: This creature gains deathtouch until end of turn. (Any amount of damage it deals to a
//! creature is enough to destroy it.)
// End of the generated card header.
// Provisional (unread c466be6d3a0d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NarnamCobra
    .abilities(
        &[Ability::activated(Cost::mana(mana("{G}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
