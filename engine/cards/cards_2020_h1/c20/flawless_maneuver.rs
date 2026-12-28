// Generated from the card store by `just card header`: notes go below the end marker.
//! Flawless Maneuver {2}{W}
//! Instant
//!
//! If you control a commander, you may cast this spell without paying its mana cost.
//! Creatures you control gain indestructible until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlawlessManeuver
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        Duration::EndOfTurn,
    ))])
    .casting(&[CastingOption::alternative_if(
        &exists(&permanents(Filter::All(&[yours(), Filter::Commander]))),
        mana("{0}"),
        &[],
    )])
    .card();
