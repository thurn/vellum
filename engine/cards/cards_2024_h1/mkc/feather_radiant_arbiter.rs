// Generated from the card store by `just card header`: notes go below the end marker.
//! Feather, Radiant Arbiter {R}{W}{W}
//! Legendary Creature — Angel, 4/3
//!
//! Flying, lifelink
//! Whenever you cast a noncreature spell that targets only Feather, you may choose any number of
//! other creatures that spell could target and pay {2} for each of those creatures. If you do, for
//! each of those creatures, copy that spell. The copy targets that creature. (Copies of permanent
//! spells become tokens.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const AIMED_HERE: Trigger = Trigger::casts(
    Players::You,
    Filter::All(&[
        noncreature(),
        Filter::Targets {
            what: &Recipients::Permanents(Objects::This),
            only: true,
        },
    ]),
);

pub static CARD: CardDef = Printed::FeatherRadiantArbiter
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[Ability::triggered(&AIMED_HERE).effect(&Effect::OnStack(
        StackEffect::CopyForPaidTargets(mana("{2}")),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
