// Generated from the card store by `just card header`: notes go below the end marker.
//! Hancock, Ghoulish Mayor {2}{B}
//! Legendary Creature — Zombie Mutant Advisor, 2/1
//!
//! Each other creature you control that's a Zombie or Mutant gets +X/+X, where X is the number of
//! counters on Hancock.
//! Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the
//! battlefield under its owner's control with a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HancockGhoulishMayor
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Zombie),
                    Filter::Subtype(Subtype::Mutant),
                ]),
            ]))),
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::AllCounters(&Objects::This),
                &Amount::AllCounters(&Objects::This),
                PtSigns::Plus,
            )],
        })
        .where_x(),
        Ability::undying(),
    ])
    .wordings(&[Wording::of(0).says_each()])
    .card();
