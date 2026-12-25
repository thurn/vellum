// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonsilver Key {2}
//! Artifact
//!
//! {1}, {T}, Sacrifice this artifact: Search your library for an artifact card with a mana ability
//! or a basic land card, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoonsilverKey
    .abilities(&[Ability::activated(Cost::of(
        ManaCost::generic(1),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .effect(&search(
        you(),
        Filter::AnyOf(&[
            Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::HasManaAbility]),
            Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ]),
        ]),
        Found::RevealToHand,
    ))])
    .card();
