// Generated from the card store by `just card header`: notes go below the end marker.
//! Powerstone Shard {3}
//! Artifact
//!
//! {T}: Add {C} for each artifact you control named Powerstone Shard.
// End of the generated card header.
// Phase draft fcfa12e344ec: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PowerstoneShard
    .abilities(&[Ability::mana_of(
        Cost::TAP,
        &[Term::counted(
            ManaColor::Colorless,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
                Filter::Named("Powerstone Shard"),
            ]))),
        )],
    )])
    .card();
