// Generated from the card store by `just card header`: notes go below the end marker.
//! Fertilid {2}{G}
//! Creature — Elemental, 0/0
//!
//! This creature enters with two +1/+1 counters on it.
//! {1}{G}, Remove a +1/+1 counter from this creature: Target player searches their library for a
//! basic land card, puts it onto the battlefield tapped, then shuffles.
// End of the generated card header.
// Phase draft 5d516d3c6207: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fertilid
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        )),
        Ability::activated(Cost::of(
            mana("{1}{G}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .target(&TargetSpec::player())
        .effect(&search(
            target_player(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefieldTapped,
        )),
    ])
    .card();
