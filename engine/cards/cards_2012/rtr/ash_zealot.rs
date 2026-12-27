// Generated from the card store by `just card header`: notes go below the end marker.
//! Ash Zealot {R}{R}
//! Creature — Human Warrior, 2/2
//!
//! First strike, haste
//! Whenever a player casts a spell from a graveyard, this creature deals 3 damage to that player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshZealot
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::HASTE))
    .abilities(&[Ability::triggered(
        &const { Trigger::casts_from(Players::EachPlayer, Filter::Any, Zone::Graveyard) },
    )
    .effect(&deal_damage_to(that_player(), 3))])
    .card();
