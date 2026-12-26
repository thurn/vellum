// Generated from the card store by `just card header`: notes go below the end marker.
//! Ivy, Gleeful Spellthief {G}{U}
//! Legendary Creature — Faerie Rogue, 2/1
//!
//! Flying
//! Whenever a player casts a spell that targets only a single creature other than Ivy, you may copy
//! that spell. The copy targets Ivy. (A copy of an Aura spell becomes a token.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Whenever a player casts a spell that targets only a single creature other than Ivy".
const AIMED_ELSEWHERE: Trigger = Trigger::casts(
    Players::EachPlayer,
    Filter::Targets {
        what: &Recipients::Permanents(Objects::Other(&Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::Types(Types::CREATURE),
        })),
        only: true,
    },
);

static COPY: Effect = Effect::OnStack(StackEffect::CopyTargeting {
    of: Objects::TriggeredOn,
    to: Objects::This,
});

pub static CARD: CardDef = Printed::IvyGleefulSpellthief
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&AIMED_ELSEWHERE).effect(&may(you(), &COPY))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
