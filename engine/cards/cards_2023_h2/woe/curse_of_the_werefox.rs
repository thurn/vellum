// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of the Werefox {2}{G}
//! Sorcery
//!
//! Create a Monster Role token attached to target creature you control. When you do, that creature
//! fights up to one target creature you don't control. (If you control another Role on it, put that
//! one into the graveyard. Enchanted creature gets +1/+1 and has trample. Creatures that fight each
//! deal damage equal to their power to the other.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{MONSTER_ROLE, create_role};

const ENCHANTED: Objects = target();

pub static CARD: CardDef = Printed::CurseOfTheWerefox
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&sequence(&[
                Effect::Keyword(&create_role(&MONSTER_ROLE, target())),
                reflexive_carrying_objects(Condition::Did, 1, &ENCHANTED),
            ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Not(&yours())]),
            ))
            .effect(&fight(Objects::Carried, target())),
    ])
    .card()
    .creating(&[&MONSTER_ROLE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
