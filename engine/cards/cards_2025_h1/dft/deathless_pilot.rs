// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathless Pilot {1}{B}
//! Creature — Zombie Pilot, 2/2
//!
//! This creature saddles Mounts and crews Vehicles as though its power were 2 greater.
//! {3}{B}: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::DeathlessPilot
    .abilities(&[
        Ability::rule_change(&crews_with(Objects::This, CrewPower::Plus(2))),
        Ability::activated(Cost::mana(mana("{3}{B}")))
            .in_graveyard()
            .effect(&return_to_hand(this())),
    ])
    .card();
