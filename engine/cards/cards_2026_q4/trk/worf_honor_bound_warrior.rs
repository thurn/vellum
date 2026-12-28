// Generated from the card store by `just card header`: notes go below the end marker.
//! Worf, Honor-Bound Warrior {R/W}{R/W}
//! Legendary Creature — Klingon Warrior Officer, 1/1
//!
//! Whenever you attack while creatures you control have total power 8 or greater, double Worf's
//! power until end of turn.
//! Tap two untapped artifacts and/or creatures you control: Put a +1/+1 counter on Worf. Activate
//! only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WorfHonorBoundWarrior
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You))
            .triggers_while(&Condition::Compare(
                Amount::Power(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(8),
            ))
            .effect(&modify(
                this(),
                &[Modification::MultiplyPt {
                    factor: 2,
                    power: true,
                    toughness: false,
                }],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of_parts(&[CostPart::tap_n(
            Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
            2,
        )]))
        .as_a_sorcery()
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
