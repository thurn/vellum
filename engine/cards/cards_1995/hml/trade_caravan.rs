// Generated from the card store by `just card header`: notes go below the end marker.
//! Trade Caravan {W}
//! Creature — Human Nomad, 1/1
//!
//! At the beginning of your upkeep, put a currency counter on this creature.
//! Remove two currency counters from this creature: Untap target basic land. Activate only during
//! an opponent's upkeep.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::TradeCaravan
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::Currency, 1)),
            Ability::activated(Cost::of_parts(&[CostPart::remove_n(
                CounterKind::Currency,
                2,
            )]))
            .only_if(&Condition::During {
                turn: Some(Players::EachOpponent),
                point: TurnPoint::Step(TurnStep::Upkeep),
            })
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ])))
            .effect(&Effect::Untap(target())),
        ])
        .card();
