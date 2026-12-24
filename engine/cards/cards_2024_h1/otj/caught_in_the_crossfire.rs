// Generated from the card store by `just card header`: notes go below the end marker.
//! Caught in the Crossfire {R}{R}
//! Instant
//!
//! Spree (Choose one or more additional costs.)
//! + {1} — Caught in the Crossfire deals 2 damage to each outlaw creature. (Assassins, Mercenaries,
//!   Pirates, Rogues, and Warlocks are outlaws.)
//! + {1} — Caught in the Crossfire deals 2 damage to each non-outlaw creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaughtInTheCrossfire
    .abilities(&[Ability::modal(&Modal::spree(&[
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::OUTLAW,
                ]))),
                amount: Amount::Fixed(2),
            },
            &[],
        )
        .costed(mana("{1}"), None),
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::OUTLAW),
                ]))),
                amount: Amount::Fixed(2),
            },
            &[],
        )
        .costed(mana("{1}"), None),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
