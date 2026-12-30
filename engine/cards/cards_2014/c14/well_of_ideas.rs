// Generated from the card store by `just card header`: notes go below the end marker.
//! Well of Ideas {5}{U}
//! Enchantment
//!
//! When this enchantment enters, draw two cards.
//! At the beginning of each other player's draw step, that player draws an additional card.
//! At the beginning of your draw step, draw two additional cards.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WellOfIdeas
    .abilities(&[
        when_enters(&draw(you(), 2)),
        Ability::triggered(&Trigger::step(TurnStep::Draw, Players::EachPlayer))
            .only_if(&Condition::Not(&Condition::TurnOf(Players::You)))
            .effect(&draw(that_player(), 1)),
        Ability::triggered(&Trigger::step(TurnStep::Draw, Players::You)).effect(&draw(you(), 2)),
    ])
    .card();
