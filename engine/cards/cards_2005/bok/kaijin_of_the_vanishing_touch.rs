// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaijin of the Vanishing Touch {1}{U}
//! Creature — Spirit, 0/3
//!
//! Defender (This creature can't attack.)
//! Whenever this creature blocks a creature, return that creature to its owner's hand at end of
//! combat. (Return it only if it's on the battlefield.)
// End of the generated card header.
// Provisional (unread 4f176498076c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KaijinOfTheVanishingTouch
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
