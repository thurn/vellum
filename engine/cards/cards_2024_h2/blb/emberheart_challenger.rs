// Generated from the card store by `just card header`: notes go below the end marker.
//! Emberheart Challenger {1}{R}
//! Creature — Mouse Warrior, 2/2
//!
//! Haste
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! Valiant — Whenever this creature becomes the target of a spell or ability you control for the
//! first time each turn, exile the top card of your library. Until end of turn, you may play that
//! card.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmberheartChallenger
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::prowess(),
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY.whose(Players::You))
            .first_time_each_turn()
            .valiant()
            .effect(&sequence(&[
                exile(top_of_library(&you(), 1)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played(),
                ),
            ])),
    ])
    .card();
