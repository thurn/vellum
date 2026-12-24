// Generated from the card store by `just card header`: notes go below the end marker.
//! Political Trickery {2}{U}
//! Sorcery
//!
//! Exchange control of target land you control and target land an opponent controls. (This effect
//! lasts indefinitely.)
// End of the generated card header.
// Provisional (unread db6cd4a8b0f9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PoliticalTrickery
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
            TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::EachOpponent),
            ])),
        ])
        .effect(&exchange_control(nth_target(0), nth_target(1)))])
    .card();
