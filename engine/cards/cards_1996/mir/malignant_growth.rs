// Generated from the card store by `just card header`: notes go below the end marker.
//! Malignant Growth {3}{G}{U}
//! Enchantment
//!
//! Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! At the beginning of your upkeep, put a growth counter on this enchantment.
//! At the beginning of each opponent's draw step, that player draws an additional card for each
//! growth counter on this enchantment, then this enchantment deals damage to the player equal to
//! the number of cards they drew this way.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::MalignantGrowth
        .abilities(&[
            Ability::cumulative_upkeep(Cost::mana(mana("{1}"))),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::Growth, 1)),
            Ability::triggered(&Trigger::step(TurnStep::Draw, Players::EachOpponent)).effect(
                &sequence(&[
                    Effect::Draw {
                        player: that_player(),
                        count: Amount::Counters(Objects::This, CounterKind::Growth),
                    },
                    Effect::DealDamage {
                        to: Recipients::Players(that_player()),
                        amount: Amount::ThatMany,
                    },
                ]),
            ),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GROWTH: &str = Card::MalignantGrowth;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("an opponent draws a card for the growth counter and takes 1 damage")
                .at(2, P1, TurnStep::End)
                .battlefield(P0, &[GROWTH, Card::Island])
                .library(P0, &[Card::Island; 4])
                .library(P1, &[Card::Island; 4])
                .actions(&[
                    ME.chooses(DecisionKind::TriggerOrder, GROWTH),
                    Resolve,
                    Resolve,
                    ME.yes(),
                    advance_to(4, TurnStep::Draw),
                    Resolve,
                    THEM.life(19),
                    THEM.has(Zone::Hand, Card::Island, 2),
                ]),
        ];
}
