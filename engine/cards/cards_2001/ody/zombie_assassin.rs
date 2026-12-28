// Generated from the card store by `just card header`: notes go below the end marker.
//! Zombie Assassin {4}{B}
//! Creature — Zombie Assassin, 3/2
//!
//! {T}, Exile two cards from your graveyard and this creature: Destroy target nonblack creature. It
//! can't be regenerated.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZombieAssassin
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::exile(2, Zone::Graveyard, Filter::Any),
        CostPart::EXILE,
    ]))
    .target(&TargetSpec::permanent(Filter::All(&[
        creature(),
        Filter::Not(&Filter::Colors(Colors::BLACK)),
    ])))
    .effect(&destroy_without_regeneration(target()))])
    .card();
