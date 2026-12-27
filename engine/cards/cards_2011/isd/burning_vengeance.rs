// Generated from the card store by `just card header`: notes go below the end marker.
//! Burning Vengeance {2}{R}
//! Enchantment
//!
//! Whenever you cast a spell from your graveyard, this enchantment deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread ac7e6e5ec8ab, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurningVengeance
    .abilities(&[Ability::triggered(
        &const { Trigger::casts_from(Players::You, Filter::Any, Zone::Graveyard) },
    )
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(2))])
    .card();
