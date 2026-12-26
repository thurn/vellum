// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Diviner {U}{B}
//! Creature — Zombie Wizard, 2/3
//!
//! {T}, Remove a counter from an artifact, creature, land, or planeswalker you control: Draw a
//! card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulDiviner
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::remove_any_counter_from(Filter::Types(
            Types::ARTIFACT
                .union(Types::CREATURE)
                .union(Types::LAND)
                .union(Types::PLANESWALKER),
        )),
    ]))
    .effect(&draw(you(), 1))])
    .card();
