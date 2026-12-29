// Generated from the card store by `just card header`: notes go below the end marker.
//! Cleon, Merry Champion {2}{R}
//! Legendary Creature — Human Soldier, 2/2
//!
//! Double strike
//! Heroic — Whenever you cast a spell that targets Cleon, exile the top card of your library. You
//! may play that card until the end of your next turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CleonMerryChampion
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&sequence(&[
                exile(top_of_library(&you(), 1)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfYourNextTurn,
                    CastTerms::PLAIN.played(),
                ),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
