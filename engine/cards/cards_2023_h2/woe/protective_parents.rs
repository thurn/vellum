// Generated from the card store by `just card header`: notes go below the end marker.
//! Protective Parents {2}{W}
//! Creature — Human Peasant, 3/2
//!
//! When this creature dies, create a Young Hero Role token attached to up to one target creature
//! you control. (If you control another Role on it, put that one into the graveyard. Enchanted
//! creature has "Whenever this creature attacks, if its toughness is 3 or less, put a +1/+1 counter
//! on it.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{YOUNG_HERO_ROLE, create_role};

pub static CARD: CardDef = Printed::ProtectiveParents
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&Effect::Keyword(&create_role(&YOUNG_HERO_ROLE, target())))])
    .card()
    .creating(&[&YOUNG_HERO_ROLE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
