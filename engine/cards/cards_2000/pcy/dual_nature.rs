// Generated from the card store by `just card header`: notes go below the end marker.
//! Dual Nature {4}{G}{G}
//! Enchantment
//!
//! Whenever a nontoken creature enters, its controller creates a token that's a copy of that
//! creature.
//! Whenever a nontoken creature leaves the battlefield, exile all tokens with the same name as that
//! creature.
//! When this enchantment leaves the battlefield, exile all tokens created with this enchantment.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONTOKEN_CREATURE: Filter = Filter::All(&[nontoken(), Filter::Types(Types::CREATURE)]);

pub static CARD: CardDef = Printed::DualNature
    .abilities(&[
        Ability::triggered(&Trigger::of(
            vellum_card::TriggerEvent::Enters,
            vellum_card::Subject::A(NONTOKEN_CREATURE),
        ))
        .effect(&create_copy(
            controller_of(Objects::TriggeredOn),
            Objects::TriggeredOn,
        )),
        Ability::triggered(&Trigger::of(
            vellum_card::TriggerEvent::Leaves,
            vellum_card::Subject::A(NONTOKEN_CREATURE),
        ))
        .effect(&exile(permanents(Filter::All(&[
            Filter::Token,
            Filter::SameNameAs(&Objects::TriggeredOn),
        ])))),
        Ability::triggered(&Trigger::LEAVES).effect(&exile(permanents(Filter::All(&[
            Filter::Token,
            Filter::CreatedWithThis,
        ])))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
