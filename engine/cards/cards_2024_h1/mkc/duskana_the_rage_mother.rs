// Generated from the card store by `just card header`: notes go below the end marker.
//! Duskana, the Rage Mother {2}{R}{G}{W}
//! Legendary Creature — Bear, 5/5
//!
//! When Duskana enters, draw a card for each creature you control with base power and toughness
//! 2/2.
//! Whenever a creature you control with base power and toughness 2/2 attacks, it gets +3/+3 until
//! end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASE_2_2: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    base_power_is(2),
    base_toughness_is(2),
]);

pub static CARD: CardDef = Printed::DuskanaTheRageMother
    .abilities(&[
        when_enters(&Effect::Draw {
            player: you(),
            count: Amount::Count(&permanents(BASE_2_2)),
        }),
        Ability::triggered(
            &const { Trigger::of(TriggerEvent::Attacks, vellum_card::Subject::A(BASE_2_2)) },
        )
        .effect(&modify(
            that_card(),
            &[Modification::ModifyPt(3, 3)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
