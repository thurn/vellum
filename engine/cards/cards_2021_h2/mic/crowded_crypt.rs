// Generated from the card store by `just card header`: notes go below the end marker.
//! Crowded Crypt {2}{B}
//! Artifact
//!
//! {T}: Add {B}.
//! Whenever a creature you control dies, put a corpse counter on this artifact.
//! {4}{B}{B}, {T}, Sacrifice this artifact: Create a 2/2 black Zombie creature token with decayed
//! for each corpse counter on this artifact. (A creature with decayed can't block. When it attacks,
//! sacrifice it at end of combat.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ZOMBIE_DECAYED;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::CrowdedCrypt
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::Corpse, 1)),
        Ability::activated(Cost::of(
            mana("{4}{B}{B}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&create_tokens_arriving(
            you(),
            &ZOMBIE_DECAYED,
            Amount::Counters(Objects::This, CounterKind::Corpse),
            Arrival::NONE,
        )),
    ])
    .card()
    .creating(&[&ZOMBIE_DECAYED]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
