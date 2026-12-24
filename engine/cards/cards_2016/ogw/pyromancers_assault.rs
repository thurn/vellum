// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyromancer's Assault {3}{R}
//! Enchantment
//!
//! Whenever you cast your second spell each turn, this enchantment deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread dfc7ca99cad4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PyromancersAssault
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
    )
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(2))])
    .card();
