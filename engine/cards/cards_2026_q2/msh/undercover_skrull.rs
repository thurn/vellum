// Generated from the card store by `just card header`: notes go below the end marker.
//! Undercover Skrull {1}{G}
//! Creature — Skrull Shapeshifter Villain, 1/1
//!
//! As long as there are two or more creature cards in your graveyard, this creature gets +2/+2 and
//! is all creature types.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UndercoverSkrull
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
                Comparison::AtLeast,
                Amount::Fixed(2),
            )),
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddEveryCreatureType,
            ],
        }),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
