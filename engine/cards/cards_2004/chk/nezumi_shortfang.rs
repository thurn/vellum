// Generated from the card store by `just card header`: notes go below the end marker.
//! Nezumi Shortfang {1}{B}
//! Creature — Rat Rogue, 1/1
//!
//! {1}{B}, {T}: Target opponent discards a card. Then if that player has no cards in hand, flip
//! this creature.
//!
//! Stabwhisker the Odious
//! Legendary Creature — Rat Shaman, 3/3
//!
//! At the beginning of each opponent's upkeep, that player loses 1 life for each card fewer than
//! three in their hand.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::NezumiShortfang,
    PrintedShape::NezumiShortfang,
    &[
        Printed::NezumiShortfang.abilities(&[Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[CostPart::TAP],
        ))
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            discard(target_player(), 1),
            if_then(
                Condition::Compare(
                    Amount::Count(&hand_of(&target_player())),
                    Comparison::Equal,
                    Amount::Fixed(0),
                ),
                &flip(this()),
            ),
        ]))]),
        Printed::StabwhiskerTheOdious.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            Players::EachOpponent,
        ))
        .effect(&Effect::LoseLife {
            player: that_player(),
            amount: Amount::Difference(
                &Amount::Fixed(3),
                &Amount::Count(&hand_of(&Players::ThatPlayer)),
            ),
        })]),
    ],
);
