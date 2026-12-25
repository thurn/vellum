// Generated from the card store by `just card header`: notes go below the end marker.
//! Brink of Madness {2}{B}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, if you have no cards in hand, sacrifice this enchantment and
//! target opponent discards their hand.
// End of the generated card header.
// Provisional (unread 586369f56629, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrinkOfMadness
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&hand_of(&Players::You)),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                sacrifice(this()),
                Effect::Discard {
                    player: target_player(),
                    count: Amount::Count(&hand_of(&target_player())),
                },
            ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
