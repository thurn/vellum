// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain Michael Burnham {2}{R}
//! Legendary Creature — Human Officer, 3/3
//!
//! Trample
//! Landfall — Whenever a land you control enters, Captain Burnham deals 1 damage to each opponent.
//! If this is the second time this ability has resolved this turn, put a +1/+1 counter on Captain
//! Burnham.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::CaptainMichaelBurnham
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(1),
            },
            if_then(
                Condition::Compare(
                    Amount::TimesResolvedThisTurn,
                    Comparison::Equal,
                    Amount::Fixed(2),
                ),
                &add_counters(this(), CounterKind::PlusOne, 1),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
