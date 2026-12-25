// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Eldraine {3}{B}
//! Battle — Siege, defense 4
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, target opponent discards two cards.
//!
//! Prickle Faeries
//! Creature — Faerie, 2/2
//!
//! Flying
//! At the beginning of each opponent's upkeep, if that player has two or fewer cards in hand, this
//! creature deals 2 damage to them.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfEldraine,
    PrintedShape::InvasionOfEldraine,
    &[
        Printed::InvasionOfEldraine.abilities(&[
            Ability::siege(),
            Ability::triggered(&Trigger::ENTERS)
                .target(&TargetSpec::opponent())
                .effect(&discard(target_player(), 2)),
        ]),
        Printed::PrickleFaeries
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::triggered(&Trigger::step(
                TurnStep::Upkeep,
                Players::EachOpponent,
            ))
            .only_if(&Condition::Compare(
                Amount::Count(&hand_of(&Players::ThatPlayer)),
                Comparison::AtMost,
                Amount::Fixed(2),
            ))
            .effect(&deal_damage_to(that_player(), 2))])
            .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])]),
    ],
);
