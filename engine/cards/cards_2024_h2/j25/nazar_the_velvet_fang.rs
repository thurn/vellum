// Generated from the card store by `just card header`: notes go below the end marker.
//! Nazar, the Velvet Fang {3}{B}
//! Legendary Creature — Vampire Warlock, 3/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Whenever you gain life, put a feeding counter on Nazar.
//! Whenever Nazar attacks, you may remove three feeding counters from it. If you do, you draw three
//! cards and you lose 3 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NazarTheVelvetFang
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            this(),
            CounterKind::Feeding,
            1,
        )),
        whenever_attacks(&sequence(&[
            may(you(), &remove_counters(this(), CounterKind::Feeding, 3)),
            if_then(
                Condition::Did,
                &sequence(&[draw(you(), 3), lose_life(you(), 3)]),
            ),
        ])),
    ])
    .wordings(&[Wording::of(1)
        .says_you_at(&[1, 2])
        .joined(&[Join::Stop, Join::And])
        .refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
