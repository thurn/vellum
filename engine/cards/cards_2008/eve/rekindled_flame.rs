// Generated from the card store by `just card header`: notes go below the end marker.
//! Rekindled Flame {2}{R}{R}
//! Sorcery
//!
//! Rekindled Flame deals 4 damage to any target.
//! At the beginning of your upkeep, if an opponent has no cards in hand, you may return this card
//! from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 39242a0fe34d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RekindledFlame
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(4)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .in_graveyard()
            .only_if(&Condition::Compare(
                Amount::Fewest(
                    Players::EachOpponent,
                    &Amount::Count(&hand_of(&Players::You)),
                ),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&may(you(), &return_to_hand(this()))),
    ])
    .card();
