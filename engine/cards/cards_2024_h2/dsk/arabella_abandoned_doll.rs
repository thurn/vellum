// Generated from the card store by `just card header`: notes go below the end marker.
//! Arabella, Abandoned Doll {R}{W}
//! Legendary Artifact Creature — Toy, 1/3
//!
//! Whenever Arabella attacks, it deals X damage to each opponent and you gain X life, where X is
//! the number of creatures you control with power 2 or less.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArabellaAbandonedDoll
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .where_x()
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    power_at_most(2),
                ]))),
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    power_at_most(2),
                ]))),
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
