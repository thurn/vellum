// Generated from the card store by `just card header`: notes go below the end marker.
//! Epicenter {4}{R}
//! Sorcery
//!
//! Target player sacrifices a land of their choice.
//! Threshold — Each player sacrifices all lands they control instead if there are seven or more
//! cards in your graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THRESHOLD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

const LANDS: Filter = Filter::Types(Types::LAND);

pub static CARD: CardDef = Printed::Epicenter
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&if_else(
            THRESHOLD,
            &sacrifice(permanents(LANDS)),
            &sacrifice_chosen(target_player(), LANDS, 1),
        ))])
    .flavor_words(&[FlavorWord::instead_last(0, "Threshold")])
    .card();
