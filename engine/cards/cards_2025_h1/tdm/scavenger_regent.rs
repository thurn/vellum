// Generated from the card store by `just card header`: notes go below the end marker.
//! Scavenger Regent {3}{B}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Ward—Discard a card.
//!
//! Exude Toxin {X}{B}{B}
//! Sorcery — Omen
//!
//! Each non-Dragon creature gets -X/-X until end of turn. (Then shuffle this card into its owner's
//! library.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NON_DRAGON_CREATURES: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Subtype(Subtype::Dragon)),
]));

pub static CARD: CardDef = card_with_shape(
    Card::ScavengerRegent,
    PrintedShape::ScavengerRegent,
    &[
        Printed::ScavengerRegent
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::ward(Cost::of_parts(&[CostPart::discard(
                Filter::Any,
            )]))]),
        Printed::ExudeToxin.abilities(&[Ability::spell().effect(&modify(
            NON_DRAGON_CREATURES,
            &[Modification::minus_pt_by(&Amount::X, &Amount::X)],
            Duration::EndOfTurn,
        ))]),
    ],
);
