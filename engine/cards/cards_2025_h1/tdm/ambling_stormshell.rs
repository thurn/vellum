// Generated from the card store by `just card header`: notes go below the end marker.
//! Ambling Stormshell {3}{U}{U}
//! Creature — Turtle, 5/9
//!
//! Ward {2}
//! Whenever this creature attacks, put three stun counters on it and draw three cards. (If a
//! permanent with a stun counter would become untapped, remove one from it instead.)
//! Whenever you cast a Turtle spell, untap this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmblingStormshell
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        whenever_attacks(&sequence(&[
            add_counters(this(), CounterKind::Stun, 3),
            draw(you(), 3),
        ])),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Subtype(Subtype::Turtle),
        ))
        .effect(&Effect::Untap(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
