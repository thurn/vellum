// Generated from the card store by `just card header`: notes go below the end marker.
//! Titanic Ultimatum {R}{R}{G}{G}{G}{W}{W}
//! Sorcery
//!
//! Until end of turn, creatures you control get +5/+5 and gain first strike, trample, and lifelink.
// End of the generated card header.
// Provisional (unread 4b8f93b00bfa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TitanicUltimatum
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[
            Modification::ModifyPt(5, 5),
            Modification::AddKeywords(
                Keywords::FIRST_STRIKE
                    .union(Keywords::TRAMPLE)
                    .union(Keywords::LIFELINK),
            ),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
