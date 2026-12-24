// Generated from the card store by `just card header`: notes go below the end marker.
//! Kor Aeronaut {W}{W}
//! Creature — Kor Soldier, 2/2
//!
//! Kicker {1}{W} (You may pay an additional {1}{W} as you cast this spell.)
//! Flying
//! When this creature enters, if it was kicked, target creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 37f0a4dbc5a5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KorAeronaut
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{W}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
