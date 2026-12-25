// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Membrane {1}{R}{R}
//! Creature — Wall, 0/5
//!
//! Defender; reach (This creature can block creatures with flying.)
//! Whenever this creature blocks a creature, return that creature to its owner's hand at end of
//! combat.
// End of the generated card header.
// Provisional (unread cfe5014bc0ce, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherMembrane
    .keywords(Keywords::DEFENDER.union(Keywords::REACH))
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
