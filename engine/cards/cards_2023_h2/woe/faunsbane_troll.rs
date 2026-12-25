// Generated from the card store by `just card header`: notes go below the end marker.
//! Faunsbane Troll {2}{B}{G}
//! Creature — Troll, 4/4
//!
//! When this creature enters, create a Monster Role token attached to it. (Enchanted creature gets
//! +1/+1 and has trample.)
//! {1}, Sacrifice an Aura attached to this creature: This creature fights target creature you don't
//! control. If that creature would die this turn, exile it instead. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{MONSTER_ROLE, create_role};

pub static CARD: CardDef = Printed::FaunsbaneTroll
    .abilities(&[
        when_enters(&Effect::Keyword(&create_role(&MONSTER_ROLE, this()))),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::sacrifice(Filter::All(&[
                Filter::Subtype(Subtype::Aura),
                Filter::AttachedTo(&Objects::This),
            ]))],
        ))
        .as_a_sorcery()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Whose(&Players::You)),
        ])))
        .effect(&sequence(&[
            fight(this(), target()),
            exile_instead_if_dies_this_turn(target()),
        ])),
    ])
    .card()
    .creating(&[&MONSTER_ROLE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
