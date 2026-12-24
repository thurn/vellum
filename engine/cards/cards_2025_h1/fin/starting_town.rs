// Generated from the card store by `just card header`: notes go below the end marker.
//! Starting Town
//! Land — Town
//!
//! This land enters tapped unless it's your first, second, or third turn of the game.
//! {T}: Add {C}.
//! {T}, Pay 1 life: Add one mana of any color.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StartingTown
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED)
            .only_if(&Condition::NOT_IN_YOUR_FIRST_THREE_TURNS),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]),
            ManaSet::any_color(1),
        ),
    ])
    .card();
