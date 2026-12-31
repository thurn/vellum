// Generated from the card store by `just card header`: notes go below the end marker.
//! Cyclone {2}{G}{G}
//! Enchantment
//!
//! At the beginning of your upkeep, put a wind counter on this enchantment, then sacrifice this
//! enchantment unless you pay {G} for each wind counter on it. If you pay, this enchantment deals
//! damage equal to the number of wind counters on it to each creature and each player.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const WINDS: Amount = Amount::Counters(Objects::This, CounterKind::Wind);
const PRICE: &[CostPart] = &[CostPart::ManaForEach(ManaColor::Green, &WINDS)];

pub static CARD: CardDef = Printed::Cyclone
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            add_counters(this(), CounterKind::Wind, 1),
            unless(&sacrifice(this()), you(), Cost::of_parts(PRICE)),
            if_then(
                if_you_do(),
                &Effect::DealDamage {
                    to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
                    amount: WINDS,
                },
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then]).says_if_you_pay()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
