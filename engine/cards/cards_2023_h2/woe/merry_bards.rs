// Generated from the card store by `just card header`: notes go below the end marker.
//! Merry Bards {2}{R}
//! Creature — Human Bard, 3/2
//!
//! When this creature enters, you may pay {1}. When you do, create a Young Hero Role token attached
//! to target creature you control. (If you control another Role on it, put that one into the
//! graveyard. Enchanted creature has "Whenever this creature attacks, if its toughness is 3 or
//! less, put a +1/+1 counter on it.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{YOUNG_HERO_ROLE, create_role};

pub static CARD: CardDef = Printed::MerryBards
    .abilities(&[
        when_enters(&sequence(&[
            may_pay(you(), mana("{1}")),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&Effect::Keyword(&create_role(&YOUNG_HERO_ROLE, target()))),
    ])
    .card()
    .creating(&[&YOUNG_HERO_ROLE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
