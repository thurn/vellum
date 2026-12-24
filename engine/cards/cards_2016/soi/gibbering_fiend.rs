// Generated from the card store by `just card header`: notes go below the end marker.
//! Gibbering Fiend {1}{R}
//! Creature — Devil, 2/1
//!
//! When this creature enters, it deals 1 damage to each opponent.
//! Delirium — At the beginning of each opponent's upkeep, if there are four or more card types
//! among cards in your graveyard, this creature deals 1 damage to that player.
// End of the generated card header.
// Provisional (unread 501ad1b48a91, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GibberingFiend
    .abilities(&[
        when_enters(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent))
            .only_if(&Condition::Compare(
                Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .effect(&deal_damage_to(that_player(), 1)),
    ])
    .flavor_words(&[FlavorWord::new(1, "Delirium")])
    .card();
