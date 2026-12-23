// Generated from the card store by `just card header`: notes go below the end marker.
//! Thopter Engineer {2}{R}
//! Creature — Human Artificer, 1/3
//!
//! When this creature enters, create a 1/1 colorless Thopter artifact creature token with flying.
//! Artifact creatures you control have haste. (They can attack and {T} as soon as they come under
//! your control.)
// End of the generated card header.
// Phase draft 7642f9a6493b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Thopter Engineer
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::ThopterEngineer
    .abilities(&[
        when_enters(&create_tokens(you(), &THOPTER, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
    ])
    .card()
    .creating(&[&THOPTER]);
