// Generated from the card store by `just card header`: notes go below the end marker.
//! Mardu Monument {2}
//! Artifact
//!
//! When this artifact enters, search your library for a basic Mountain, Plains, or Swamp card,
//! reveal it, put it into your hand, then shuffle.
//! {2}{R}{W}{B}, {T}, Sacrifice this artifact: Create three 1/1 red Warrior creature tokens. They
//! gain menace and haste until end of turn. Activate only as a sorcery. (A creature with menace
//! can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WARRIOR: CardDef = Token::WarriorToken.card();

pub static CARD: CardDef = Printed::MarduMonument
    .abilities(&[
        when_enters(&search(
            you(),
            Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Mountain),
                    Filter::Subtype(Subtype::Plains),
                    Filter::Subtype(Subtype::Swamp),
                ]),
            ]),
            Found::RevealToHand,
        )),
        Ability::activated(Cost::of(
            mana("{2}{R}{W}{B}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .as_a_sorcery()
        .effect(&sequence(&[
            create_tokens(you(), &WARRIOR, 3),
            modify(
                those(),
                &[Modification::AddKeywords(
                    Keywords::MENACE.union(Keywords::HASTE),
                )],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card()
    .creating(&[&WARRIOR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
