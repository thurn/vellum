// Generated from the card store by `just card header`: notes go below the end marker.
//! Eye of Yawgmoth {3}
//! Artifact
//!
//! {3}, {T}, Sacrifice a creature: Reveal a number of cards from the top of your library equal to
//! the sacrificed creature's power. Put one into your hand and exile the rest.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Put one into your hand" of the revealed cards.
static ONE: Choose = Choose {
    count: 1,
    up_to: false,
    filter: Filter::Any,
    to: PutTo::Hand { reveal: false },
    different: None,
};

pub static CARD: CardDef = Printed::EyeOfYawgmoth
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}"),
        &[CostPart::TAP, CostPart::sacrifice(creature())],
    ))
    .effect(&dig_looking(
        you(),
        Amount::Power(Objects::Paid(CostAction::Sacrifice)),
        Taken::ChooseRevealed(&ONE),
        LibraryRest::Exile,
    ))])
    .card();
