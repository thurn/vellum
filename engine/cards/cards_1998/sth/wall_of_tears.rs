// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Tears {1}{U}
//! Creature — Wall, 0/4
//!
//! Defender (This creature can't attack.)
//! Whenever this creature blocks a creature, return that creature to its owner's hand at end of
//! combat.
// End of the generated card header.
// Provisional (unread f0c8da92609c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfTears
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&const { Trigger::blocks_a(&Filter::Types(Types::CREATURE)) })
            .effect(&delay_with(1, Objects::TriggeredOn)),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&return_to_hand(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .card();
