// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruin Raider {2}{B}
//! Creature — Orc Pirate, 3/2
//!
//! Raid — At the beginning of your end step, if you attacked this turn, reveal the top card of your
//! library and put that card into your hand. You lose life equal to the card's mana value.
// End of the generated card header.
// Provisional (unread c7fdf4bb44a5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuinRaider
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&sequence(&[
                reveal(top_of_library(&you(), 1)),
                return_to_hand(those()),
                Effect::LoseLife {
                    player: you(),
                    amount: Amount::ManaValue(those()),
                },
            ])),
    ])
    .wordings(&[Wording::of(0)
        .says_you_at(&[1])
        .joined(&[Join::Stop])
        .refers(&[
            (0, Reference::That(ReferenceNoun::Card)),
            (1, Reference::The(ReferenceNoun::Card)),
        ])])
    .card();
