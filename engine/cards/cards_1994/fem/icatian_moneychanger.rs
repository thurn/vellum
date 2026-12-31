// Generated from the card store by `just card header`: notes go below the end marker.
//! Icatian Moneychanger {W}
//! Creature — Human, 0/2
//!
//! This creature enters with three credit counters on it.
//! When this creature enters, it deals 3 damage to you.
//! At the beginning of your upkeep, put a credit counter on this creature.
//! Sacrifice this creature: You gain 1 life for each credit counter on this creature. Activate only
//! during your upkeep.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::IcatianMoneychanger
        .abilities(&[
            Ability::replacing(&Replacement::enters_with_counters(
                CounterKind::Credit,
                &Amount::Fixed(3),
            )),
            when_enters(&deal_damage_to(you(), 3)),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::Credit, 1)),
            Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
                .only_if(&Condition::During {
                    turn: Some(Players::You),
                    point: TurnPoint::Step(TurnStep::Upkeep),
                })
                .effect(&Effect::GainLife {
                    player: you(),
                    amount: Amount::Counters(Objects::This, CounterKind::Credit),
                }),
        ])
        .wordings(&[
            Wording::of(0).refers(&[(1, Reference::It)]),
            Wording::of(1).refers(&[(1, Reference::It)]),
            Wording::of(3).refers(&[(1, Reference::Name)]),
        ])
        .card();
