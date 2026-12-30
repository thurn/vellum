// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyfire Phoenix {2}{R}{R}
//! Creature — Phoenix, 3/3
//!
//! Flying, haste
//! When you cast your commander, return this card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_COMMANDER: Filter =
    Filter::All(&[Filter::Commander, Filter::Owned(&Players::You)]);

pub static CARD: CardDef = Printed::SkyfirePhoenix
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, YOUR_COMMANDER))
            .in_graveyard()
            .effect(&return_to_battlefield(this())),
    ])
    .card();
