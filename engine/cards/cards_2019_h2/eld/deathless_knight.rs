// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathless Knight {B/G}{B/G}{B/G}{B/G}
//! Creature — Skeleton Knight, 4/2
//!
//! Haste
//! When you gain life for the first time each turn, return this card from your graveyard to your
//! hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::DeathlessKnight
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&const { Trigger::gains_life(Players::You) })
            .first_time_each_turn()
            .in_zones(ZoneSet::GRAVEYARD)
            .effect(&return_to_hand(this_card_in_graveyard())),
    ])
    .card();
