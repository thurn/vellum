// Generated from the card store by `just card header`: notes go below the end marker.
//! Halana and Alena, Partners {2}{R}{G}
//! Legendary Creature — Human Ranger, 2/3
//!
//! Reach (This creature can block creatures with flying.)
//! First strike (This creature deals combat damage before creatures without first strike.)
//! At the beginning of combat on your turn, put X +1/+1 counters on another target creature you
//! control, where X is Halana and Alena's power. That creature gains haste until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HalanaAndAlenaPartners
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::REACH))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .where_x()
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&sequence(&[
                Effect::AddCounters {
                    objects: target(),
                    kind: CounterKind::PlusOne,
                    count: Amount::Power(Objects::This),
                },
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
