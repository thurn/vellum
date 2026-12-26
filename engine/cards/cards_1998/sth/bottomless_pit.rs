// Generated from the card store by `just card header`: notes go below the end marker.
//! Bottomless Pit {1}{B}{B}
//! Enchantment
//!
//! At the beginning of each player's upkeep, that player discards a card at random.
// End of the generated card header.
// Provisional (unread 908059583a78, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BottomlessPit
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .effect(&discard_at_random(that_player(), Amount::Fixed(1))),
    ])
    .card();
