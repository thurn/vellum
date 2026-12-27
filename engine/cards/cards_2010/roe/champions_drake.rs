// Generated from the card store by `just card header`: notes go below the end marker.
//! Champion's Drake {1}{U}
//! Creature — Drake, 1/1
//!
//! Flying
//! This creature gets +3/+3 as long as you control a creature with three or more level counters on
//! it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A creature with three or more level counters on it", among yours.
static LEVELED: Objects = permanents(Filter::All(&[
    creature(),
    Filter::Whose(&Players::You),
    with_counters_at_least(CounterKind::Level, 3),
]));

pub static CARD: CardDef = Printed::ChampionsDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&LEVELED),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::ModifyPt(3, 3)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DRAKE: &str = Card::ChampionsDrake;
    const STUDENT: &str = Card::StudentOfWarfare;
    const HEXMAGE: &str = Card::VampireHexmage;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the third level counter gives the bonus, and losing the counters ends it")
            .interaction(&[STUDENT, HEXMAGE])
            .battlefield(P0, &[DRAKE, HEXMAGE, Card::Plains])
            .permanents(
                P0,
                &[Permanent::new(STUDENT).counters(CounterKind::Level, 2)],
            )
            .actions(&[
                ME.pt(DRAKE, 1, 1),
                ME.activates(STUDENT, 0),
                Resolve,
                ME.pt(DRAKE, 4, 4),
                ME.activates(HEXMAGE, 0),
                ME.targets(STUDENT),
                Resolve,
                ME.pt(DRAKE, 1, 1),
            ]),
        Scenario::new("two leveled creatures give the bonus once")
            .interaction(&[STUDENT, Card::CoralhelmCommander])
            .battlefield(P0, &[DRAKE])
            .permanents(
                P0,
                &[
                    Permanent::new(STUDENT).counters(CounterKind::Level, 3),
                    Permanent::new(Card::CoralhelmCommander).counters(CounterKind::Level, 4),
                ],
            )
            .actions(&[ME.pt(DRAKE, 4, 4)]),
        Scenario::new("a leveled creature that an opponent takes gives no bonus")
            .interaction(&[STUDENT, Card::ActOfTreason])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[DRAKE])
            .permanents(
                P0,
                &[Permanent::new(STUDENT).counters(CounterKind::Level, 3)],
            )
            .battlefield(P1, &[Card::Mountain; 3])
            .hand(P1, &[Card::ActOfTreason])
            .actions(&[
                ME.pt(DRAKE, 4, 4),
                THEM.casts(Card::ActOfTreason),
                THEM.targets(STUDENT),
                Resolve,
                THEM.controls(STUDENT, 1),
                ME.pt(DRAKE, 1, 1),
            ]),
    ];
}
