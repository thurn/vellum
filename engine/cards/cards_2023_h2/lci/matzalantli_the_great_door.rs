// Generated from the card store by `just card header`: notes go below the end marker.
//! Matzalantli, the Great Door {3}
//! Legendary Artifact
//!
//! {T}: Draw a card, then discard a card.
//! {4}, {T}: Transform Matzalantli. Activate only if there are four or more permanent types among
//! cards in your graveyard. (Artifact, battle, creature, enchantment, land, and planeswalker are
//! permanent types.)
//!
//! The Core
//! Legendary Land
//!
//! (Transforms from Matzalantli.)
//! Fathomless descent — {T}: Add X mana of any one color, where X is the number of permanent cards
//! in your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Activate only if there are four or more permanent types among cards in your graveyard."
const FOUR_PERMANENT_TYPES: Condition = Condition::Compare(
    Amount::Distinct(Quality::PermanentType, &graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = card_with_shape(
    Card::MatzalantliTheGreatDoor,
    PrintedShape::MatzalantliTheGreatDoor,
    &[
        Printed::MatzalantliTheGreatDoor.abilities(&[
            Ability::activated(Cost::TAP).effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
            Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
                .only_if(&FOUR_PERMANENT_TYPES)
                .effect(&transform(this())),
        ]),
        Printed::TheCore
            .abilities(&[Ability::mana_of(
                Cost::TAP,
                &[Term::counted_of_one_color(Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::PERMANENT),
                )))],
            )])
            .flavor_words(&[FlavorWord::new(0, "Fathomless descent")]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
