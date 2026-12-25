// Generated from the card store by `just card header`: notes go below the end marker.
//! Tamiyo's Logbook {2}{U}
//! Artifact — Book
//!
//! {5}{U}, {T}: Draw a card. This ability costs {1} less to activate for each other artifact you
//! control.
// End of the generated card header.
// Provisional (unread c95eeecf5fe9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TamiyosLogbook
    .abilities(&[
        Ability::activated(Cost::of(mana("{5}{U}"), &[CostPart::TAP]))
            .costs_less_by(&Amount::Count(&Objects::Other(&permanents(Filter::All(
                &[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)],
            )))))
            .effect(&draw(you(), 1)),
    ])
    .card();
