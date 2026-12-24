// Generated from the card store by `just card header`: notes go below the end marker.
//! Lumbering Worldwagon {2}{G}
//! Artifact — Vehicle, */4
//!
//! This Vehicle's power is equal to the number of lands you control.
//! Whenever this Vehicle enters or attacks, you may search your library for a basic land card, put
//! it onto the battlefield tapped, then shuffle.
//! Crew 4
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = may(
    you(),
    &search(
        you(),
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        Found::OntoBattlefieldTapped,
    ),
);

pub static CARD: CardDef = Printed::LumberingWorldwagon
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))))],
        }),
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
        Ability::crew(4),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
