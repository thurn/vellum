// Generated from the card store by `just card header`: notes go below the end marker.
//! Armory Paladin {1}{R}{W}
//! Creature — Human Knight, 3/3
//!
//! Trample
//! Whenever you cast an Aura or Equipment spell, exile the top card of your library. You may play
//! that card until the end of your next turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmoryPaladin
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Aura),
            Filter::Subtype(Subtype::Equipment),
        ]),
    ))
    .effect(&sequence(&[
        exile(top_of_library(&you(), 1)),
        permit_cast(
            you(),
            those(),
            Duration::EndOfYourNextTurn,
            CastTerms::PLAIN.played(),
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
