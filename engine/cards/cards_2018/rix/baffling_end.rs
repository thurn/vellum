// Generated from the card store by `just card header`: notes go below the end marker.
//! Baffling End {1}{W}
//! Enchantment
//!
//! When this enchantment enters, exile target creature an opponent controls with mana value 3 or
//! less.
//! When this enchantment leaves the battlefield, target opponent creates a 3/3 green Dinosaur
//! creature token with trample.
// End of the generated card header.
// Phase draft 25b49255be01: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Baffling End
use vellum_card::SpecIx;
static DINOSAUR: CardDef = Token::DinosaurToken.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = Printed::BafflingEnd
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&exile(target())),
        Ability::triggered(&Trigger::LEAVES)
            .target(&TargetSpec::opponent())
            .effect(&create_tokens(
                Players::Target(SpecIx::new(0)),
                &DINOSAUR,
                1,
            )),
    ])
    .card()
    .creating(&[&DINOSAUR]);
