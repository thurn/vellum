// Generated from the card store by `just card header`: notes go below the end marker.
//! Anticognition {1}{U}
//! Instant
//!
//! Counter target creature or planeswalker spell unless its controller pays {2}. If an opponent has
//! eight or more cards in their graveyard, instead counter that spell, then scry 2.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Anticognition
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&if_else(
            Condition::Compare(
                Amount::Most(
                    Players::EachOpponent,
                    &Amount::Count(&graveyard_of(&Players::You)),
                ),
                Comparison::AtLeast,
                Amount::Fixed(8),
            ),
            &sequence(&[counter(target()), scry(you(), 2)]),
            &unless_its_controller_pays(&counter(target()), mana("{2}")),
        ))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::Then]).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Spell)),
    ])])
    .card();
