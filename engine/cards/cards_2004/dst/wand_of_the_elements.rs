// Generated from the card store by `just card header`: notes go below the end marker.
//! Wand of the Elements {4}
//! Artifact
//!
//! {T}, Sacrifice an Island: Create a 2/2 blue Elemental creature token with flying.
//! {T}, Sacrifice a Mountain: Create a 3/3 red Elemental creature token.
// End of the generated card header.
// Provisional (unread 91d4134bb99d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ELEMENTAL: CardDef = unprinted_token(
    "Elemental Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Elemental]),
    Colors::BLUE,
    Some((2, 2)),
)
.keywords(Keywords::FLYING)
.card();
static ELEMENTAL_2: CardDef = unprinted_token(
    "Elemental Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Elemental]),
    Colors::RED,
    Some((3, 3)),
)
.card();

pub static CARD: CardDef = Printed::WandOfTheElements
    .abilities(&[
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Subtype(Subtype::Island)),
        ]))
        .effect(&create_tokens(you(), &ELEMENTAL, 1)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Subtype(Subtype::Mountain)),
        ]))
        .effect(&create_tokens(you(), &ELEMENTAL_2, 1)),
    ])
    .card()
    .creating(&[&ELEMENTAL, &ELEMENTAL_2]);
