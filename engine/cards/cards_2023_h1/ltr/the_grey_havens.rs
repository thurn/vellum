// Generated from the card store by `just card header`: notes go below the end marker.
//! The Grey Havens
//! Legendary Land
//!
//! When The Grey Havens enters, scry 1.
//! {T}: Add {C}.
//! {T}: Add one mana of any color among legendary creature cards in your graveyard.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Legendary creature cards".
const LEGENDARY_CREATURE: Filter = Filter::All(&[
    Filter::Supertypes(Supertypes::LEGENDARY),
    Filter::Types(Types::CREATURE),
]);

pub static CARD: CardDef = Printed::TheGreyHavens
    .abilities(&[
        when_enters(&scry(you(), 1)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_of(Cost::TAP, &[Term::colors_in_graveyard(&LEGENDARY_CREATURE)]),
    ])
    .card();
