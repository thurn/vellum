// Generated from the card store by `just card header`: notes go below the end marker.
//! Graf Rats {1}{B}
//! Creature — Rat, 2/1
//!
//! At the beginning of combat on your turn, if you both own and control this creature and a
//! creature named Midnight Scavengers, exile them, then meld them into Chittering Host.
// End of the generated card header.
// Provisional (unread ac9d20151ec0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::GrafRats,
    PrintedShape::GrafRats,
    &[
        Printed::GrafRats.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::BeginningOfCombat,
            Players::You,
        ))
        .only_if(&own_and_control_meld_pair(Filter::Types(Types::CREATURE)))
        .effect(&meld(Filter::Types(Types::CREATURE)))]),
    ],
);
