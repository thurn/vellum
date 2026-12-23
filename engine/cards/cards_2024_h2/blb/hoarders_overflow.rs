// Generated from the card store by `just card header`: notes go below the end marker.
//! Hoarder's Overflow {1}{R}
//! Enchantment
//!
//! When this enchantment enters and whenever you expend 4, put a stash counter on it. (You expend 4
//! as you spend your fourth total mana to cast spells during a turn.)
//! {1}{R}, Sacrifice this enchantment: Discard your hand, then draw cards equal to the number of
//! stash counters on this enchantment.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EXPEND4: Trigger = Trigger::expends(Players::You, 4);

pub static CARD: CardDef = Printed::HoardersOverflow
    .abilities(&[
        Ability::triggered(&const { Trigger::ENTERS.also(&EXPEND4) }).effect(&add_counters(
            this(),
            CounterKind::Stash,
            1,
        )),
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::SACRIFICE])).effect(&sequence(&[
            Effect::Discard {
                player: you(),
                count: Amount::Count(&hand_of(&Players::You)),
            },
            Effect::Draw {
                player: you(),
                count: Amount::Counters(Objects::This, CounterKind::Stash),
            },
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
