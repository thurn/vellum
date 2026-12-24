// Generated from the card store by `just card header`: notes go below the end marker.
//! Pawpatch Recruit {G}
//! Creature — Rabbit Warrior, 2/1
//!
//! Offspring {2} (You may pay an additional {2} as you cast this spell. If you do, when this
//! creature enters, create a 1/1 token copy of it.)
//! Trample
//! Whenever a creature you control becomes the target of a spell or ability an opponent controls,
//! put a +1/+1 counter on target creature you control other than that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "A creature you control becomes the target of a spell or ability an opponent controls".
const TARGETED: Trigger = Trigger::of(
    TriggerEvent::BecomesTarget,
    Subject::A(creature_you_control()),
)
.whose(Players::EachOpponent);

pub static CARD: CardDef = Printed::PawpatchRecruit
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::offspring(),
        Ability::triggered(&TARGETED)
            .target(&TargetSpec::permanent(creature_you_control()).other_than_that())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .casting(&[CastingOption::Offspring(mana("{2}"))])
    .excepts(&[CopyException::ONE_ONE])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
