// Generated from the card store by `just card header`: notes go below the end marker.
//! Ice-Fang Coatl {G}{U}
//! Snow Creature — Snake, 1/1
//!
//! Flash
//! Flying
//! When this creature enters, draw a card.
//! This creature has deathtouch as long as you control at least three other snow permanents.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IceFangCoatl
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Whose(&Players::You),
                    Filter::Supertypes(Supertypes::SNOW),
                ])))),
                Comparison::AtLeast,
                Amount::Fixed(3),
            )),
            modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
