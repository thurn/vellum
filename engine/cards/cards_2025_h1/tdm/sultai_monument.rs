// Generated from the card store by `just card header`: notes go below the end marker.
//! Sultai Monument {2}
//! Artifact
//!
//! When this artifact enters, search your library for a basic Swamp, Forest, or Island card, reveal
//! it, put it into your hand, then shuffle.
//! {2}{B}{G}{U}, {T}, Sacrifice this artifact: Create two 2/2 black Zombie Druid creature tokens.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sultai Monument
static ZOMBIE_DRUID: CardDef = Token::ZombieDruidToken.card();

pub static CARD: CardDef = Printed::SultaiMonument
    .abilities(&[
        when_enters(&search(
            you(),
            Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Swamp),
                    Filter::Subtype(Subtype::Forest),
                    Filter::Subtype(Subtype::Island),
                ]),
            ]),
            Found::RevealToHand,
        )),
        Ability::activated(Cost::of(
            mana("{2}{B}{G}{U}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .as_a_sorcery()
        .effect(&create_tokens(you(), &ZOMBIE_DRUID, 2)),
    ])
    .card()
    .creating(&[&ZOMBIE_DRUID]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
