// Generated from the card store by `just card header`: notes go below the end marker.
//! Eladamri's Vineyard {G}
//! Enchantment
//!
//! At the beginning of each player's first main phase, that player adds {G}{G}.
// End of the generated card header.
// Provisional (unread 3c35ea4f4546, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EladamrisVineyard
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::EachPlayer)).effect(
            &add_mana_of_kind(that_player(), ManaColor::Green, Amount::Fixed(2)),
        ),
    ])
    .card();
