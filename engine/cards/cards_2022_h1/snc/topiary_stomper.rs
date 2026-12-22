// Generated from the card store by `just card header`: notes go below the end marker.
//! Topiary Stomper {1}{G}{G}
//! Creature — Plant Dinosaur, 4/4
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! When this creature enters, search your library for a basic land card, put it onto the
//! battlefield tapped, then shuffle.
//! This creature can't attack or block unless you control seven or more lands.
// End of the generated card header.
// Phase draft 59d8d44a3399: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TopiaryStomper
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        when_enters(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefieldTapped,
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(7),
        ))),
    ])
    .card();
