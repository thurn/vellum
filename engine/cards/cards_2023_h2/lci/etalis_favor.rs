// Generated from the card store by `just card header`: notes go below the end marker.
//! Etali's Favor {2}{R}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! When this Aura enters, discover 3. (Exile cards from the top of your library until you exile a
//! nonland card with mana value 3 or less. Cast it without paying its mana cost or put it into your
//! hand. Put the rest on the bottom in a random order.)
//! Enchanted creature gets +1/+1 and has trample.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DISCOVER: Effect = discover!(Amount::Fixed(3));

pub static CARD: CardDef = Printed::EtalisFavor
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        when_enters(&DISCOVER),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
