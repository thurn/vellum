// Generated from the card store by `just card header`: notes go below the end marker.
//! Exile into Darkness {4}{B}
//! Sorcery
//!
//! Target player sacrifices a creature of their choice with mana value 3 or less.
//! At the beginning of your upkeep, if you have more cards in hand than each opponent, you may
//! return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExileIntoDarkness
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&sacrifice_chosen(
                target_player(),
                Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most(3)]),
                1,
            )),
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
    .card();
