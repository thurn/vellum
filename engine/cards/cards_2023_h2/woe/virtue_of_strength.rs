// Generated from the card store by `just card header`: notes go below the end marker.
//! Virtue of Strength {5}{G}{G}
//! Enchantment
//!
//! If you tap a basic land for mana, it produces three times as much of that mana instead.
//!
//! Garenbrig Growth {G}
//! Sorcery — Adventure
//!
//! Return target creature or land card from your graveyard to your hand. (Then exile this card. You
//! may cast the enchantment later from exile.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TRIPLE_MANA: ManaChange = ManaChange::Multiplies {
    tapped: Filter::All(&[land(), Filter::Supertypes(Supertypes::BASIC)]),
    by: 3,
};

pub static CARD: CardDef = card_with_shape(
    Card::VirtueOfStrength,
    PrintedShape::VirtueOfStrength,
    &[
        Printed::VirtueOfStrength.abilities(&[Ability::mana_change(&TRIPLE_MANA)]),
        Printed::GarenbrigGrowth.abilities(&[Ability::spell()
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::AnyOf(&[creature(), land()]),
                yours(),
            ])))
            .effect(&return_to_hand(target()))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
