// Generated from the card store by `just card header`: notes go below the end marker.
//! Cyclopean Tomb {4}
//! Artifact
//!
//! {2}, {T}: Put a mire counter on target non-Swamp land. That land is a Swamp for as long as it
//! has a mire counter on it. Activate only during your upkeep.
//! When this artifact is put into a graveyard from the battlefield, at the beginning of each of
//! your upkeeps for the rest of the game, remove all mire counters from a land that a mire counter
//! was put onto with this artifact but that a mire counter has not been removed from with this
//! artifact.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MIRE: CounterKind = CounterKind::Mire;

pub static CARD: CardDef = Printed::CyclopeanTomb
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Not(&Filter::Subtype(Subtype::Swamp)),
            ])))
            .only_if(&Condition::During {
                turn: Some(Players::You),
                point: TurnPoint::Step(TurnStep::Upkeep),
            })
            .effect(&sequence(&[
                add_counters(target(), MIRE, 1),
                modify(
                    target(),
                    &[Modification::SetLandTypes(BasicLandTypes::SWAMP)],
                    Duration::WhileAffectedHas(MIRE),
                ),
            ])),
        Ability::triggered(&Trigger::DIES).effect(&grant_trigger(2)),
        Ability::triggered(
            &Trigger::step(TurnStep::Upkeep, Players::You).until(Duration::Indefinite),
        )
        .effect(&sequence(&[
            choose(
                you(),
                Objects::Matching(
                    &Objects::NotedByThisStill(MIRE),
                    Filter::All(&[Filter::Types(Types::LAND), Filter::WithCounter(Some(MIRE))]),
                ),
                Prompt::new(Purpose::Choose).most(1),
            ),
            Effect::Counters(CounterEffect::RemoveCounters {
                objects: Objects::Those,
                kind: Some(MIRE),
                count: Amount::AllCounters(&Objects::Those),
                up_to: false,
            }),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TOMB: &str = Card::CyclopeanTomb;
    const DISENCHANT: &str = Card::Disenchant;
    const MIRE: CounterKind = CounterKind::Mire;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Cyclopean Tomb floods two lands and drains one each upkeep once destroyed",
    )
    .interaction(&[DISENCHANT])
    .at(1, P0, TurnStep::Upkeep)
    .hand(P0, &[DISENCHANT])
    .battlefield(
        P0,
        &[TOMB, Card::Plains, Card::Plains, Card::Plains, Card::Plains],
    )
    .library(P0, &[Card::Island; 6])
    .battlefield(P1, &[Card::Forest, Card::Mountain, Prop::Artifact])
    .library(P1, &[Card::Island; 6])
    .actions(&[
        ME.activates(TOMB, 0),
        ME.targets(Card::Forest),
        Resolve,
        THEM.counters(Card::Forest, MIRE, 1),
        THEM.has_subtype(Card::Forest, Subtype::Swamp, true),
        THEM.has_subtype(Card::Forest, Subtype::Forest, false),
        advance_to(3, TurnStep::Upkeep),
        ME.activates(TOMB, 0),
        ME.targets(Card::Mountain),
        Resolve,
        ME.casts(DISENCHANT),
        ME.targets(TOMB),
        Resolve,
        Resolve,
        ME.has(Zone::Graveyard, TOMB, 1),
        advance_to(5, TurnStep::Upkeep),
        stack(1),
        Resolve,
        ME.picks(Card::Mountain),
        THEM.counters(Card::Mountain, MIRE, 0),
        THEM.has_subtype(Card::Mountain, Subtype::Mountain, true),
        THEM.has_subtype(Card::Mountain, Subtype::Swamp, false),
        THEM.counters(Card::Forest, MIRE, 1),
        advance_to(7, TurnStep::Upkeep),
        Resolve,
        THEM.counters(Card::Forest, MIRE, 0),
        THEM.has_subtype(Card::Forest, Subtype::Forest, true),
        advance_to(9, TurnStep::PrecombatMain),
        THEM.controls(Card::Forest, 1),
    ])];
}
