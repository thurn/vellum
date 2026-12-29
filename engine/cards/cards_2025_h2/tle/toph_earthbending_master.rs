// Generated from the card store by `just card header`: notes go below the end marker.
//! Toph, Earthbending Master {3}{G}
//! Legendary Creature — Human Warrior Ally, 2/4
//!
//! Landfall — Whenever a land you control enters, you get an experience counter.
//! Whenever you attack, earthbend X, where X is the number of experience counters you have. (Target
//! land you control becomes a 0/0 creature with haste that's still a land. Put X +1/+1 counters on
//! it. When it dies or is exiled, return it to the battlefield tapped.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TophEarthbendingMaster
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .effect(&add_player_counters(you(), CounterKind::Experience, 1)),
        Ability::triggered(&Trigger::attack(Players::You))
            .target(&earthbend_target())
            .effect(&earthbend(
                target(),
                Amount::PlayerCounters(Players::You, CounterKind::Experience),
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
