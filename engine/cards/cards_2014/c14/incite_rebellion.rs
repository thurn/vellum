// Generated from the card store by `just card header`: notes go below the end marker.
//! Incite Rebellion {4}{R}{R}
//! Sorcery
//!
//! For each player, Incite Rebellion deals damage to that player and each creature that player
//! controls equal to the number of creatures they control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The creatures that player controls.
const THEIR_CREATURES: Objects = permanents_controlled_by(&Players::ThatPlayer, creature());

pub static CARD: CardDef = Printed::InciteRebellion
    .abilities(&[Ability::spell().effect(&for_each_player(
        each_player(),
        &Effect::DealDamage {
            to: Recipients::Both(that_player(), THEIR_CREATURES),
            amount: Amount::Count(&THEIR_CREATURES),
        },
    ))])
    .card();
