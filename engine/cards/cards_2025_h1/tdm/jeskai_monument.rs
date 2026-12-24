// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeskai Monument {2}
//! Artifact
//!
//! When this artifact enters, search your library for a basic Island, Mountain, or Plains card,
//! reveal it, put it into your hand, then shuffle.
//! {1}{U}{R}{W}, {T}, Sacrifice this artifact: Create two 1/1 white Bird creature tokens with
//! flying. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Jeskai Monument
static BIRD: CardDef = Token::BirdTokenW.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::JeskaiMonument
    .abilities(&[
        when_enters(&search(
            you(),
            Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Island),
                    Filter::Subtype(Subtype::Mountain),
                    Filter::Subtype(Subtype::Plains),
                ]),
            ]),
            Found::RevealToHand,
        )),
        Ability::activated(Cost::of(
            mana("{1}{U}{R}{W}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .as_a_sorcery()
        .effect(&create_tokens(you(), &BIRD, 2)),
    ])
    .card()
    .creating(&[&BIRD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
