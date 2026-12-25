// Generated from the card store by `just card header`: notes go below the end marker.
//! Join the Dead {1}{B}{B}
//! Instant
//!
//! Target creature gets -5/-5 until end of turn.
//! Descend 4 — That creature gets -10/-10 until end of turn instead if there are four or more
//! permanent cards in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JoinTheDead
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::PERMANENT),
                )),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ),
            &modify(
                target(),
                &[Modification::ModifyPt(-10, -10)],
                Duration::EndOfTurn,
            ),
            &modify(
                target(),
                &[Modification::ModifyPt(-5, -5)],
                Duration::EndOfTurn,
            ),
        ))])
    .card();
