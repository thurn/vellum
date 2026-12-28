// Generated from the card store by `just card header`: notes go below the end marker.
//! Stitch Together {B}{B}
//! Sorcery
//!
//! Return target creature card from your graveyard to your hand.
//! Threshold — Return that card from your graveyard to the battlefield instead if there are seven
//! or more cards in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static THRESHOLD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

pub static CARD: CardDef = Printed::StitchTogether
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])))
        .effect(&if_else(
            THRESHOLD,
            &return_to_battlefield(target()),
            &return_to_hand(target()),
        ))])
    .flavor_words(&[FlavorWord::instead_last(0, "Threshold")])
    .card();
