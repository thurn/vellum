// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirrorwing Dragon {3}{R}{R}
//! Creature — Dragon, 4/5
//!
//! Flying
//! Whenever a player casts an instant or sorcery spell that targets only this creature, that player
//! copies that spell for each other creature they control that the spell could target. Each copy
//! targets a different one of those creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An instant or sorcery spell that targets only this creature".
const AIMED_HERE: Trigger = Trigger::casts(
    Players::EachPlayer,
    Filter::All(&[
        instant_or_sorcery(),
        Filter::Targets {
            what: &Recipients::Permanents(Objects::This),
            only: true,
        },
    ]),
);

/// "Each other creature they control that the spell could target".
static COPY: Effect = Effect::OnStack(StackEffect::CopyForEachLegal {
    of: Objects::TriggeredOn,
    among: &Objects::Other(&permanents_controlled_by(
        &Players::ThatPlayer,
        Filter::All(&[
            creature(),
            Filter::CouldBeTargetedBy(&Objects::TriggeredOn),
        ]),
    )),
});

pub static CARD: CardDef = Printed::MirrorwingDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&AIMED_HERE).effect(&COPY)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
