// Generated from the card store by `just card header`: notes go below the end marker.
//! Volrath the Fallen {3}{B}{B}{B}
//! Legendary Creature — Phyrexian Shapeshifter, 6/4
//!
//! {1}{B}, Discard a creature card: Volrath gets +X/+X until end of turn, where X is the discarded
//! card's mana value.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::CostAction;

pub static CARD: CardDef = Printed::VolrathTheFallen
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{B}"),
        &[CostPart::discard(Filter::Types(Types::CREATURE))],
    ))
    .where_x()
    .effect(&modify(
        this(),
        &[Modification::plus_pt_by(
            &Amount::ManaValue(Objects::Paid(CostAction::Discard)),
            &Amount::ManaValue(Objects::Paid(CostAction::Discard)),
        )],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
