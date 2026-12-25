// Generated from the card store by `just card header`: notes go below the end marker.
//! Barbed Wire {3}
//! Artifact
//!
//! At the beginning of each player's upkeep, this artifact deals 1 damage to that player.
//! {2}: Prevent the next 1 damage that would be dealt by this artifact this turn.
// End of the generated card header.
// Provisional (unread c850b772891a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarbedWire
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .effect(&deal_damage_to(that_player(), 1)),
        Ability::activated(Cost::mana(mana("{2}"))).effect(&prevent_damage(
            Recipients::Permanents(this()),
            Prevention::Next(1),
            None,
            PreventSide::By,
            false,
        )),
    ])
    .card();
