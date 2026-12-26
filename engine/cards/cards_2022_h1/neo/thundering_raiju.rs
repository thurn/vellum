// Generated from the card store by `just card header`: notes go below the end marker.
//! Thundering Raiju {2}{R}{R}
//! Creature — Spirit, 3/3
//!
//! Haste
//! Whenever this creature attacks, put a +1/+1 counter on target creature you control. Then this
//! creature deals X damage to each opponent, where X is the number of modified creatures you
//! control other than this creature. (Equipment, Auras you control, and counters are
//! modifications.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderingRaiju
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .where_x()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Modified,
                ])))),
            },
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(1, Reference::Name), (2, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
