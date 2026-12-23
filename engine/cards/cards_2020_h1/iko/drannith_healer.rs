// Generated from the card store by `just card header`: notes go below the end marker.
//! Drannith Healer {1}{W}
//! Creature — Human Cleric, 2/2
//!
//! Whenever you cycle another card, you gain 1 life.
//! Cycling {1} ({1}, Discard this card: Draw a card.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrannithHealer
    .abilities(&[
        Ability::triggered(
            &const { Trigger::cycles(Players::You, vellum_card::Subject::Another(Filter::Any)) },
        )
        .effect(&gain_life(you(), 1)),
        Ability::cycling(mana("{1}")),
    ])
    .card();
