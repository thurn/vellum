// Generated from the card store by `just card header`: notes go below the end marker.
//! Chalice of Life {3}
//! Artifact
//!
//! {T}: You gain 1 life. Then if you have at least 10 life more than your starting life total,
//! transform this artifact.
//!
//! Chalice of Death
//! Artifact
//!
//! {T}: Target player loses 5 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ChaliceOfLife,
    PrintedShape::ChaliceOfLife,
    &[
        Printed::ChaliceOfLife.abilities(&[Ability::activated(Cost::of(
            mana(""),
            &[CostPart::TAP],
        ))
        .effect(&sequence(&[
            gain_life(you(), 1),
            if_then(
                Condition::Compare(
                    Amount::Life(Players::You),
                    Comparison::AtLeast,
                    Amount::Plus(10, &Amount::StartingLife(Players::You)),
                ),
                &transform(this()),
            ),
        ]))]),
        Printed::ChaliceOfDeath.abilities(&[Ability::activated(Cost::of(
            mana(""),
            &[CostPart::TAP],
        ))
        .target(&TargetSpec::player())
        .effect(&lose_life(target_player(), 5))]),
    ],
);
