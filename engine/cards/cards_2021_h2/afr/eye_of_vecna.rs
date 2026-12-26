// Generated from the card store by `just card header`: notes go below the end marker.
//! Eye of Vecna {2}
//! Legendary Artifact
//!
//! When Eye of Vecna enters, you draw a card and you lose 2 life.
//! At the beginning of your upkeep, you may pay {2}. If you do, you draw a card and you lose 2
//! life.
// End of the generated card header.
// Provisional (unread 9c023fd5f25b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EyeOfVecna
    .abilities(&[
        when_enters(&sequence(&[draw(you(), 1), lose_life(you(), 2)])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may_pay(you(), mana("{2}")),
            if_then(
                if_you_do(),
                &sequence(&[draw(you(), 1), lose_life(you(), 2)]),
            ),
        ])),
    ])
    .wordings(&[
        Wording::of(0).says_you().joined(&[Join::And]),
        Wording::of(1)
            .says_you_at(&[1, 2])
            .joined(&[Join::Stop, Join::And]),
    ])
    .card();
