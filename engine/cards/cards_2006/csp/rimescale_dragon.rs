// Generated from the card store by `just card header`: notes go below the end marker.
//! Rimescale Dragon {5}{R}{R}
//! Snow Creature — Dragon, 5/5
//!
//! Flying
//! {2}{S}: Tap target creature and put an ice counter on it. ({S} can be paid with one mana from a
//! snow source.)
//! Creatures with ice counters on them don't untap during their controllers' untap steps.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RimescaleDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{S}")))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::Tap(target()),
                add_counters(target(), CounterKind::Ice, 1),
            ])),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(permanents(Filter::All(&[
                creature(),
                Filter::WithCounter(Some(CounterKind::Ice)),
            ]))),
            when: When::Never,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "A creature with an ice counter untaps once Rimescale Dragon leaves the battlefield",
    )
    .interaction(&[Card::Terror])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(
        P0,
        &[
            Card::RimescaleDragon,
            Card::SnowCoveredMountain,
            Card::SnowCoveredMountain,
            Card::SnowCoveredMountain,
        ],
    )
    .library(P0, &[Card::Island; 20])
    .battlefield(P1, &[Card::Ornithopter, Card::Swamp, Card::Swamp])
    .hand(P1, &[Card::Terror])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::pass(P0),
        Action::pass(P1),
        Action::pass(P0),
        Action::pass(P1),
        Action::activate(P0, Card::RimescaleDragon, 0),
        Action::choose(P0, DecisionKind::Target, Card::Ornithopter),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::pass(P1),
        Action::pass(P1),
        Action::cast(P1, Card::Terror),
        Action::AdvanceTo {
            turn: 2,
            step: TurnStep::Upkeep,
        },
        Action::assert(Assertion::Tapped {
            player: P1,
            card: Card::Ornithopter,
            count: 0,
        }),
        Action::assert(Assertion::Counters {
            player: P1,
            card: Card::Ornithopter,
            kind: CounterKind::Ice,
            count: 1,
        }),
    ])];
}
