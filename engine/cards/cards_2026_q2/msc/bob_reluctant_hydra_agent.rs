// Generated from the card store by `just card header`: notes go below the end marker.
//! Bob, Reluctant HYDRA Agent {1}{B}
//! Legendary Creature — Human Coward Villain, 2/2
//!
//! Whenever Bob attacks alone, return him to his owner's hand. If you do, each opponent loses 2
//! life and you gain 2 life.
// End of the generated card header.
// Provisional (unread c892351ba7ce, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BobReluctantHydraAgent
    .abilities(&[Ability::triggered(
        &const { Trigger::attacks_alone(vellum_card::Subject::This, Players::You) },
    )
    .effect(&sequence(&[
        return_to_hand(this()),
        if_then(
            Condition::Did,
            &sequence(&[lose_life(each_opponent(), 2), gain_life(you(), 2)]),
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::And])
        .refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
