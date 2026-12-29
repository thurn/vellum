// Generated from the card store by `just card header`: notes go below the end marker.
//! Armory Automaton {3}
//! Artifact Creature — Construct, 2/2
//!
//! Whenever this creature enters or attacks, you may attach any number of target Equipment to it.
//! (Control of the Equipment doesn't change.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmoryAutomaton
    .abilities(
        &[Ability::triggered(&Trigger::ENTERS.also(&Trigger::ATTACKS))
            .target(&TargetSpec::up_to(
                u8::MAX,
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Equipment),
            ))
            .effect(&may(you(), &attach(target(), this())))],
    )
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
