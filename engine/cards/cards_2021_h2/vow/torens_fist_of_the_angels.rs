// Generated from the card store by `just card header`: notes go below the end marker.
//! Torens, Fist of the Angels {1}{G}{W}
//! Legendary Creature — Human Cleric, 2/2
//!
//! Training (Whenever this creature attacks with another creature with greater power, put a +1/+1
//! counter on this creature.)
//! Whenever you cast a creature spell, create a 1/1 green and white Human Soldier creature token
//! with training.
// End of the generated card header.
// Provisional (unread 53bbd6a5def8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Torens, Fist of the Angels
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken
    .abilities(&[Ability::TRAINING])
    .card();

pub static CARD: CardDef = Printed::TorensFistOfTheAngels
    .abilities(&[
        Ability::TRAINING,
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&create_tokens(you(), &HUMAN_SOLDIER, 1)),
    ])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
