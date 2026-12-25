// Generated from the card store by `just card header`: notes go below the end marker.
//! Magus of the Vineyard {G}
//! Creature — Human Wizard, 1/1
//!
//! At the beginning of each player's first main phase, that player adds {G}{G}.
// End of the generated card header.
// Provisional (unread a4db8d73ad6d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagusOfTheVineyard
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::EachPlayer)).effect(
            &add_mana_of_kind(that_player(), ManaColor::Green, Amount::Fixed(2)),
        ),
    ])
    .card();
