// Generated from the card store by `just card header`: notes go below the end marker.
//! Convalescent Care {1}{W}{W}
//! Enchantment
//!
//! At the beginning of your upkeep, if you have 5 or less life, you gain 3 life and draw a card.
// End of the generated card header.
// Provisional (unread 6a7c10f599d2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConvalescentCare
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Life(Players::You),
                Comparison::AtMost,
                Amount::Fixed(5),
            ))
            .effect(&sequence(&[gain_life(you(), 3), draw(you(), 1)])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
