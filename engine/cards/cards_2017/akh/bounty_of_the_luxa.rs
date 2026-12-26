// Generated from the card store by `just card header`: notes go below the end marker.
//! Bounty of the Luxa {2}{G}{U}
//! Enchantment
//!
//! At the beginning of your first main phase, remove all flood counters from this enchantment. If
//! no counters were removed this way, put a flood counter on this enchantment and draw a card.
//! Otherwise, add {C}{G}{U}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BountyOfTheLuxa
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You)).effect(
            &sequence(&[
                remove_all_counters_of_kind_from_this(CounterKind::Flood),
                if_else(
                    Condition::Not(&Condition::Did),
                    &sequence(&[add_counters(this(), CounterKind::Flood, 1), draw(you(), 1)]),
                    &sequence(&[
                        add_mana_of_kind(Players::You, ManaColor::Colorless, Amount::Fixed(1)),
                        add_mana_of_kind(Players::You, ManaColor::Green, Amount::Fixed(1)),
                        add_mana_of_kind(Players::You, ManaColor::Blue, Amount::Fixed(1)),
                    ]),
                ),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
