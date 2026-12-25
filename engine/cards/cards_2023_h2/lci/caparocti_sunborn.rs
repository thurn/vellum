// Generated from the card store by `just card header`: notes go below the end marker.
//! Caparocti Sunborn {2}{R}{W}
//! Legendary Creature — Human Soldier, 4/4
//!
//! Whenever Caparocti Sunborn attacks, you may tap two untapped artifacts and/or creatures you
//! control. If you do, discover 3. (Exile cards from the top of your library until you exile a
//! nonland card with mana value 3 or less. Cast it without paying its mana cost or put it into your
//! hand. Put the rest on the bottom in a random order.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DISCOVER: Effect = discover!(Amount::Fixed(3));

const ARTIFACTS_OR_CREATURES: Filter = Filter::AnyOf(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Types(Types::CREATURE),
]);

pub static CARD: CardDef = Printed::CaparoctiSunborn
    .abilities(&[Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
        may_pay_cost(
            you(),
            Cost::of_parts(&[CostPart::tap_n(ARTIFACTS_OR_CREATURES, 2)]),
        ),
        if_then(if_you_do(), &DISCOVER),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
