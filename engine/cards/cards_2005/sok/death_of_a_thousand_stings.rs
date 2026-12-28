// Generated from the card store by `just card header`: notes go below the end marker.
//! Death of a Thousand Stings {4}{B}
//! Instant — Arcane
//!
//! Target player loses 1 life and you gain 1 life.
//! At the beginning of your upkeep, if you have more cards in hand than each opponent, you may
//! return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathOfAThousandStings
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                lose_life(target_player(), 1),
                gain_life(you(), 1),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .in_graveyard()
            .only_if(&Condition::Compare(
                Amount::Count(&hand_of(&Players::You)),
                Comparison::MoreThan,
                Amount::Most(
                    Players::EachOpponent,
                    &Amount::Count(&hand_of(&Players::You)),
                ),
            ))
            .effect(&may(you(), &return_to_hand(this()))),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
