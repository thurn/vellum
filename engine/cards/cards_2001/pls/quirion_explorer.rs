// Generated from the card store by `just card header`: notes go below the end marker.
//! Quirion Explorer {1}{G}
//! Creature — Elf Druid Scout, 1/1
//!
//! {T}: Add one mana of any color that a land an opponent controls could produce.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LAND_AN_OPPONENT_CONTROLS: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::EachOpponent),
]);
static TERMS: [Term; 1] = [Term::colors_could_produce(&LAND_AN_OPPONENT_CONTROLS)];

pub static CARD: CardDef = Printed::QuirionExplorer
    .abilities(&[Ability::mana_of(Cost::TAP, &TERMS)])
    .card();
