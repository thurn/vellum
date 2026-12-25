// Generated from the card store by `just card header`: notes go below the end marker.
//! Eye of Jace {1}
//! Artifact
//!
//! At the beginning of your upkeep, surveil 1. Then if there are seven or more cards in your
//! graveyard, sacrifice this artifact, it deals 2 damage to each opponent, and you gain 2 life. (To
//! surveil 1, look at the top card of your library. You may put it into your graveyard.)
// End of the generated card header.
// Provisional (unread e9708d5257fb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EyeOfJace
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            surveil(you(), 1),
            if_then(
                Condition::Compare(
                    Amount::Count(&graveyard_of(&Players::You)),
                    Comparison::AtLeast,
                    Amount::Fixed(7),
                ),
                &sequence(&[
                    sacrifice(this()),
                    Effect::DealDamage {
                        to: Recipients::Players(each_opponent()),
                        amount: Amount::Fixed(2),
                    },
                    gain_life(you(), 2),
                ]),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen, Join::And, Join::And, Join::And])
        .refers(&[(1, Reference::It)])])
    .card();
