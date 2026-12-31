// Generated from the card store by `just card header`: notes go below the end marker.
//! Minion of Leshrac {4}{B}{B}{B}
//! Creature — Demon Minion, 5/5
//!
//! Protection from black
//! At the beginning of your upkeep, this creature deals 5 damage to you unless you sacrifice a
//! creature other than this creature. If this creature deals damage to you this way, tap it.
//! {T}: Destroy target creature or land.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MinionOfLeshrac
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLACK,
            ))],
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            unless(
                &deal_damage_to(you(), 5),
                you(),
                Cost::of_parts(&[CostPart::sacrifice(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::OneOf(&Objects::This)),
                ]))]),
            ),
            if_then(
                Condition::IsPlayer(you(), Players::DamagedThisWay),
                &Effect::Tap(this()),
            ),
        ])),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::permanent(Filter::Types(
                Types::CREATURE.union(Types::LAND),
            )))
            .effect(&destroy(target())),
    ])
    .card();
