// Generated from the card store by `just card header`: notes go below the end marker.
//! Living Lectern {1}{U}
//! Artifact Creature — Construct, 0/4
//!
//! {1}, Sacrifice this creature: Draw a card. Create a Sorcerer Role token attached to up to one
//! other target creature you control. Activate only as a sorcery. (If you control another Role on
//! it, put that one into the graveyard. Enchanted creature gets +1/+1 and has "Whenever this
//! creature attacks, scry 1.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{SORCERER_ROLE, create_role};

pub static CARD: CardDef = Printed::LivingLectern
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE]))
            .as_a_sorcery()
            .target(
                &TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&sequence(&[
                draw(you(), 1),
                Effect::Keyword(&create_role(&SORCERER_ROLE, target())),
            ])),
    ])
    .card()
    .creating(&[&SORCERER_ROLE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
