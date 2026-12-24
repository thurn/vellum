// Generated from the card store by `just card header`: notes go below the end marker.
//! Myr Quadropod {4}
//! Artifact Creature — Myr, 1/4
//!
//! {3}: Switch this creature's power and toughness until end of turn.
// End of the generated card header.
// Provisional (unread ec9cffc3ddbb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MyrQuadropod
    .abilities(
        &[Ability::activated(Cost::mana(mana("{3}"))).effect(&modify(
            this(),
            &[Modification::SwitchPt],
            Duration::EndOfTurn,
        ))],
    )
    .card();
