// Generated from the card store by `just card header`: notes go below the end marker.
//! Seedship Agrarian {3}{G}
//! Creature — Insect Scientist, 3/3
//!
//! Whenever this creature becomes tapped, create a Lander token. (It's an artifact with "{2}, {T},
//! Sacrifice this token: Search your library for a basic land card, put it onto the battlefield
//! tapped, then shuffle.")
//! Landfall — Whenever a land you control enters, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::LANDER;

pub static CARD: CardDef = Printed::SeedshipAgrarian
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&create_tokens(you(), &LANDER, 1)),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::A(Filter::All(&[land(), yours()])),
        ))
        .landfall()
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card()
    .creating(&[&LANDER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
