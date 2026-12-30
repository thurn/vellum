// Generated from the card store by `just card header`: notes go below the end marker.
//! Dusk Legion Sergeant {1}{B}
//! Creature — Vampire Soldier, 2/2
//!
//! Menace
//! {1}{B}, Sacrifice this creature: Each nontoken Vampire creature you control gains persist until
//! end of turn. (When it dies, if it had no -1/-1 counters on it, return it to the battlefield
//! under its owner's control with a -1/-1 counter on it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuskLegionSergeant
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::SACRIFICE])).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Token),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Vampire),
            ])),
            &[Modification::grant(0)],
            Duration::EndOfTurn,
        )),
    ])
    .grants(&[Ability::persist()])
    .card();
