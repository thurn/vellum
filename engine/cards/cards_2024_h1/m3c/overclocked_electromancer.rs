// Generated from the card store by `just card header`: notes go below the end marker.
//! Overclocked Electromancer {2}{R}
//! Creature — Lizard Wizard, 2/2
//!
//! At the beginning of combat on your turn, you may pay {E}{E}{E}. If you do, put a +1/+1 counter
//! on this creature.
//! Whenever this creature attacks, double its power until end of turn.
//! Whenever this creature deals combat damage to a creature, if that creature was dealt excess
//! damage this turn, you get X {E}, where X is that excess damage.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OverclockedElectromancer
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                may_pay_cost(
                    you(),
                    Cost::of(
                        ManaCost::NONE,
                        &[CostPart::PayCounters(CounterKind::Energy, 3)],
                    ),
                ),
                if_then(if_you_do(), &add_counters(this(), CounterKind::PlusOne, 1)),
            ]),
        ),
        Ability::triggered(&Trigger::ATTACKS).effect(&modify(
            this(),
            &[Modification::MultiplyPt {
                factor: 2,
                power: true,
                toughness: false,
            }],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE)
            .only_if(&Condition::Compare(
                Amount::ExcessDamage(Objects::TriggeredOn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&Effect::AddPlayerCounters {
                player: you(),
                kind: CounterKind::Energy,
                count: Amount::ExcessDamage(Objects::TriggeredOn),
            }),
    ])
    .card();
