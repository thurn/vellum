// Generated from the card store by `just card header`: notes go below the end marker.
//! Embereth Veteran {R}
//! Creature — Human Knight, 2/1
//!
//! {1}, Sacrifice this creature: Create a Young Hero Role token attached to another target
//! creature. (If you control another Role on it, put that one into the graveyard. Enchanted
//! creature has "Whenever this creature attacks, if its toughness is 3 or less, put a +1/+1 counter
//! on it.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{YOUNG_HERO_ROLE, create_role};

pub static CARD: CardDef = Printed::EmberethVeteran
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
            .effect(&Effect::Keyword(&create_role(&YOUNG_HERO_ROLE, target()))),
    ])
    .card()
    .creating(&[&YOUNG_HERO_ROLE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
