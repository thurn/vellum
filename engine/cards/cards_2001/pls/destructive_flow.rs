// Generated from the card store by `just card header`: notes go below the end marker.
//! Destructive Flow {B}{R}{G}
//! Enchantment
//!
//! At the beginning of each player's upkeep, that player sacrifices a nonbasic land of their
//! choice.
// End of the generated card header.
// Provisional (unread 434c8cacaf61, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DestructiveFlow
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &sacrifice_chosen(
                that_player(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
                ]),
                1,
            ),
        ),
    ])
    .card();
