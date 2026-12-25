// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Karsus {2}{R}{R}
//! Battle — Siege, defense 4
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, it deals 3 damage to each creature and each planeswalker.
//!
//! Refraction Elemental
//! Creature — Elemental, 4/4
//!
//! Ward—Pay 2 life.
//! Whenever you cast a spell, this creature deals 2 damage to each opponent.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfKarsus,
    PrintedShape::InvasionOfKarsus,
    &[
        Printed::InvasionOfKarsus.abilities(&[
            Ability::siege(),
            when_enters(&Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]))),
                amount: Amount::Fixed(3),
            }),
        ]),
        Printed::RefractionElemental.abilities(&[
            Ability::ward(Cost::of_parts(&[CostPart::Life(2)])),
            Ability::triggered(&Trigger::casts(you(), Filter::Any))
                .effect(&deal_damage_to(each_opponent(), 2)),
        ]),
    ],
);
