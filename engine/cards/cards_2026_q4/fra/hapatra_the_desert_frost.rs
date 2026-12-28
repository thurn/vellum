// Generated from the card store by `just card header`: notes go below the end marker.
//! Hapatra, the Desert Frost {3}{U}
//! Legendary Creature — Human Wizard, 4/3
//!
//! When Hapatra enters, for each opponent, tap up to one target creature that player controls. Put
//! a stun counter on each of those creatures. (If a permanent with a stun counter would become
//! untapped, remove one from it instead.)
//! {2}{U}: Untap target creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HapatraTheDesertFrost
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .for_each_opponent(),
            )
            .effect(&sequence(&[
                Effect::Tap(target()),
                add_counters(target(), CounterKind::Stun, 1),
            ])),
        Ability::activated(Cost::mana(mana("{2}{U}")))
            .target(&TargetSpec::creature())
            .effect(&Effect::Untap(target())),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
