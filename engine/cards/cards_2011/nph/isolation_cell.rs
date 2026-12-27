// Generated from the card store by `just card header`: notes go below the end marker.
//! Isolation Cell {4}
//! Artifact
//!
//! Whenever an opponent casts a creature spell, that player loses 2 life unless they pay {2}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IsolationCell
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::EachOpponent,
        Filter::Types(Types::CREATURE),
    ))
    .effect(&unless_pays(
        &lose_life(that_player(), 2),
        that_player(),
        mana("{2}"),
    ))])
    .card();
