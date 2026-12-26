// Generated from the card store by `just card header`: notes go below the end marker.
//! Chillerpillar {3}{U}
//! Snow Creature — Insect, 3/3
//!
//! {4}{S}{S}: Monstrosity 2. (If this creature isn't monstrous, put two +1/+1 counters on it and it
//! becomes monstrous. {S} can be paid with one mana from a snow source.)
//! As long as this creature is monstrous, it has flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Chillerpillar
    .abilities(&[
        Ability::activated(Cost::mana(mana("{4}{S}{S}"))).effect(&monstrosity(2)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Monstrous(Objects::This)),
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
