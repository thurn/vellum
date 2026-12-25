// Generated from the card store by `just card header`: notes go below the end marker.
//! Jodah's Codex {5}
//! Artifact — Book
//!
//! Domain — {5}, {T}: Draw a card. This ability costs {1} less to activate for each basic land type
//! among lands you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JodahsCodex
    .abilities(
        &[Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP]))
            .costs_less_by(&Amount::Distinct(
                Quality::BasicLandType,
                &permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ])),
            ))
            .domain()
            .effect(&draw(you(), 1))],
    )
    .card();
