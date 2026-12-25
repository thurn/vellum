// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Limbs {2}{B}
//! Creature — Zombie Wall, 0/3
//!
//! Defender (This creature can't attack.)
//! Whenever you gain life, put a +1/+1 counter on this creature.
//! {5}{B}{B}, Sacrifice this creature: Target player loses X life, where X is this creature's
//! power.
// End of the generated card header.
// Provisional (unread 19f196ec40b2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfLimbs
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::activated(Cost::of(mana("{5}{B}{B}"), &[CostPart::SACRIFICE]))
            .where_x()
            .target(&TargetSpec::player())
            .effect(&Effect::LoseLife {
                player: target_player(),
                amount: Amount::Power(Objects::This),
            }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();
