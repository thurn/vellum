// Generated from the card store by `just card header`: notes go below the end marker.
//! Justice {2}{W}{W}
//! Enchantment
//!
//! At the beginning of your upkeep, sacrifice this enchantment unless you pay {W}{W}.
//! Whenever a red creature or spell deals damage, this enchantment deals that much damage to that
//! creature's or spell's controller.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, Subject};

pub static CARD: CardDef = Printed::Justice
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless_pays(
            &sacrifice(this()),
            you(),
            mana("{W}{W}"),
        )),
        Ability::triggered(&Trigger::deals_in_all(
            Subject::A(Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::RED),
                ]),
                Filter::All(&[
                    Filter::Colors(Colors::RED),
                    Filter::InZone(Zone::Stack),
                ]),
            ])),
            Dealing::Any,
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Players(controller_of(that_card())),
            amount: Amount::Carried,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
