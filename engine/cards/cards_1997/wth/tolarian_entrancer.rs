// Generated from the card store by `just card header`: notes go below the end marker.
//! Tolarian Entrancer {1}{U}
//! Creature — Human Wizard, 1/1
//!
//! Whenever this creature becomes blocked by a creature, gain control of that creature at end of
//! combat.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TolarianEntrancer
    .abilities(&[
        Ability::triggered(&const { Trigger::becomes_blocked_by(&Filter::Types(Types::CREATURE)) })
            .effect(&delay_with(1, Objects::TriggeredOn)),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&modify(
                carried_object(),
                &[Modification::Control],
                Duration::Indefinite,
            )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
