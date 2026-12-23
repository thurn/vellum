// Generated from the card store by `just card header`: notes go below the end marker.
//! Harmonious Archon {4}{W}{W}
//! Creature — Archon, 4/5
//!
//! Flying
//! Non-Archon creatures have base power and toughness 3/3.
//! When this creature enters, create two 1/1 white Human creature tokens.
// End of the generated card header.
// Phase draft 88c87f08897f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Harmonious Archon
static HUMAN: CardDef = Token::HumanToken.card();

pub static CARD: CardDef = Printed::HarmoniousArchon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Archon)),
            ])),
            condition: None,
            modifications: &[Modification::SetBasePt(
                &Amount::Fixed(3),
                &Amount::Fixed(3),
            )],
        }),
        when_enters(&create_tokens(you(), &HUMAN, 2)),
    ])
    .card()
    .creating(&[&HUMAN]);
