// Generated from the card store by `just card header`: notes go below the end marker.
//! Font of Mythos {4}
//! Artifact
//!
//! At the beginning of each player's draw step, that player draws two additional cards.
// End of the generated card header.
// Provisional (unread c38d6dce4b71, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FontOfMythos
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Draw, Players::EachPlayer))
            .effect(&draw(that_player(), 2)),
    ])
    .card();
