// Generated from the card store by `just card header`: notes go below the end marker.
//! Vault Robber {1}{R}
//! Creature — Dwarf Rogue, 1/3
//!
//! {1}, {T}, Exile a creature card from your graveyard: Create a Treasure token. (It's an artifact
//! with "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (unread a8f7cb071bf4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::VaultRobber
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[
            CostPart::TAP,
            CostPart::exile(1, Zone::Graveyard, Filter::Types(Types::CREATURE)),
        ],
    ))
    .effect(&create_tokens(you(), &TREASURE, 1))])
    .card()
    .creating(&[&TREASURE]);
