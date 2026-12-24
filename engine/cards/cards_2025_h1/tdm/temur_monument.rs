// Generated from the card store by `just card header`: notes go below the end marker.
//! Temur Monument {2}
//! Artifact
//!
//! When this artifact enters, search your library for a basic Forest, Island, or Mountain card,
//! reveal it, put it into your hand, then shuffle.
//! {3}{G}{U}{R}, {T}, Sacrifice this artifact: Create a 5/5 green Elephant creature token. Activate
//! only as a sorcery.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Temur Monument
static ELEPHANT: CardDef = Token::ElephantTokenG55.card();

pub static CARD: CardDef = Printed::TemurMonument
    .abilities(&[
        when_enters(&search(
            you(),
            Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Forest),
                    Filter::Subtype(Subtype::Island),
                    Filter::Subtype(Subtype::Mountain),
                ]),
            ]),
            Found::RevealToHand,
        )),
        Ability::activated(Cost::of(
            mana("{3}{G}{U}{R}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .as_a_sorcery()
        .effect(&create_tokens(you(), &ELEPHANT, 1)),
    ])
    .card()
    .creating(&[&ELEPHANT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
