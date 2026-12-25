// Generated from the card store by `just card header`: notes go below the end marker.
//! Faerie Bladecrafter {2}{B}
//! Creature — Faerie Rogue, 2/2
//!
//! Flying
//! Whenever one or more Faeries you control deal combat damage to a player, put a +1/+1 counter on
//! this creature.
//! When this creature dies, each opponent loses X life and you gain X life, where X is its power.
// End of the generated card header.
// Provisional (unread 0f63b612d357, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[
        Filter::Subtype(Subtype::Faerie),
        Filter::Whose(&Players::You),
    ]),
    Players::EachPlayer,
);

pub static CARD: CardDef = Printed::FaerieBladecrafter
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::DIES)
            .where_x()
            .effect(&sequence(&[
                Effect::LoseLife {
                    player: each_opponent(),
                    amount: Amount::Power(Objects::This),
                },
                Effect::GainLife {
                    player: you(),
                    amount: Amount::Power(Objects::This),
                },
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();
