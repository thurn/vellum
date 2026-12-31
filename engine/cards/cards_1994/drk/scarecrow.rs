// Generated from the card store by `just card header`: notes go below the end marker.
//! Scarecrow {5}
//! Artifact Creature — Scarecrow, 2/2
//!
//! {6}, {T}: Prevent all damage that would be dealt to you this turn by creatures with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FLIERS: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Keywords(Keywords::FLYING),
]);

pub static CARD: CardDef = Printed::Scarecrow
    .abilities(&[
        Ability::activated(Cost::of(mana("{6}"), &[CostPart::TAP])).effect(
            &prevent_all_damage_from(&FLIERS, Recipients::Players(you())),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
