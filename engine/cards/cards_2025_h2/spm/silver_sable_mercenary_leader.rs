// Generated from the card store by `just card header`: notes go below the end marker.
//! Silver Sable, Mercenary Leader {2}{W}
//! Legendary Creature — Human Mercenary Hero, 2/3
//!
//! When Silver Sable enters, put a +1/+1 counter on another target creature.
//! Whenever Silver Sable attacks, target modified creature you control gains lifelink until end of
//! turn. (Equipment, Auras you control, and counters are modifications.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilverSableMercenaryLeader
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Modified,
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::LIFELINK)],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
