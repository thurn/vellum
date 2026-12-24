// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood-Sport Champion {1}{B}
//! Creature — Klingon Warrior, 2/2
//!
//! Kicker {2} (You may pay an additional {2} as you cast this spell.)
//! Deathtouch
//! When this creature enters, if it was kicked, other creatures you control gain deathtouch until
//! end of turn.
// End of the generated card header.
// Provisional (unread 703c2e84f787, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodSportChampion
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .effect(&modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
