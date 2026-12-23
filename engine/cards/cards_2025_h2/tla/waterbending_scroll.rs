// Generated from the card store by `just card header`: notes go below the end marker.
//! Waterbending Scroll {1}{U}
//! Artifact
//!
//! {6}, {T}: Draw a card. This ability costs {1} less to activate for each Island you control.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const ISLANDS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Island),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::WaterbendingScroll
    .abilities(
        &[Ability::activated(Cost::of(mana("{6}"), &[CostPart::TAP]))
            .costs_less_by(&ISLANDS)
            .effect(&draw(you(), 1))],
    )
    .card();
