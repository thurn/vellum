// Generated from the card store by `just card header`: notes go below the end marker.
//! Kozilek's Shrieker {2}{B}
//! Creature — Eldrazi Drone, 3/2
//!
//! Devoid (This card has no color.)
//! {C}: This creature gets +1/+0 and gains menace until end of turn. (It can't be blocked except by
//! two or more creatures. {C} represents colorless mana.)
// End of the generated card header.
// Provisional (unread 3de0596813e5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KozileksShrieker
    .keywords(Keywords::DEVOID)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{C}"))).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::MENACE),
            ],
            Duration::EndOfTurn,
        ))],
    )
    .card();
