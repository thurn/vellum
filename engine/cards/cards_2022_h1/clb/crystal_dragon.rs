// Generated from the card store by `just card header`: notes go below the end marker.
//! Crystal Dragon {4}{W}{W}
//! Creature — Dragon, 4/4
//!
//! Flying, vigilance
//!
//! Rob the Hoard {1}{W}
//! Sorcery — Adventure
//!
//! Return target artifact, enchantment, or legendary card from your graveyard to your hand. (Then
//! exile this card. You may cast the creature later from exile.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// An artifact, enchantment or legendary card of yours.
static RETURNABLE: TargetSpec = TargetSpec::one(
    TargetKind::GraveyardCard,
    Filter::All(&[
        Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::ENCHANTMENT),
            Filter::Supertypes(Supertypes::LEGENDARY),
        ]),
        yours(),
    ]),
);

pub static CARD: CardDef = card_with_shape(
    Card::CrystalDragon,
    PrintedShape::CrystalDragon,
    &[
        Printed::CrystalDragon.keywords(Keywords::FLYING.union(Keywords::VIGILANCE)),
        Printed::RobTheHoard.abilities(&[Ability::spell()
            .target(&RETURNABLE)
            .effect(&return_to_hand(target()))]),
    ],
);
