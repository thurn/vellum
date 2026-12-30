// Generated from the card store by `just card header`: notes go below the end marker.
//! Vault 112: Sadistic Simulation {2}{U}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II — Tap up to one target creature and put a stun counter on it. You get {E}{E} (two energy
//! counters).
//! III — Pay any amount of {E}. If you paid one or more {E} this way, shuffle your library, then
//! exile that many cards from the top. You may play one of those cards without paying its mana
//! cost.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vault112SadisticSimulation
    .abilities(&[
        Ability::chapters::<1, 2>()
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                Effect::Tap(target()),
                add_counters(target(), CounterKind::Stun, 1),
                add_player_counters(you(), CounterKind::Energy, 2),
            ])),
        Ability::chapters::<3, 3>().effect(&sequence(&[
            may_pay_any_counters(you(), CounterKind::Energy),
            if_then(
                Condition::Compare(
                    Amount::Paid(PaidAmount::CountersPaid),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &sequence(&[
                    shuffle(you()),
                    exile(top_of_library_amount(
                        &Players::You,
                        &Amount::Paid(PaidAmount::CountersPaid),
                    )),
                    may_play_free(you(), Objects::Those),
                ]),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0)
        .says_you_at(&[2])
        .joined(&[Join::And, Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
