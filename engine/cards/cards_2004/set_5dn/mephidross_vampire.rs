// Generated from the card store by `just card header`: notes go below the end marker.
//! Mephidross Vampire {4}{B}{B}
//! Creature — Vampire, 3/4
//!
//! Flying
//! Each creature you control is a Vampire in addition to its other creature types and has "Whenever
//! this creature deals damage to a creature, put a +1/+1 counter on this creature."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::MephidrossVampire
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[
            Modification::AddSubtype(Subtype::Vampire),
            Modification::grant(0),
        ],
    })])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (1, Reference::Name),
        (2, Reference::Name),
    ])])
    .grants(&[Ability::triggered(&Trigger::deals_damage(
        Subject::This,
        Dealing::Any,
        DealtTo::Permanent(&creature()),
    ))
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
