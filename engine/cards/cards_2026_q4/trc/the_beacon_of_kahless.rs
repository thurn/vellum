// Generated from the card store by `just card header`: notes go below the end marker.
//! The Beacon of Kahless {2}{R}
//! Legendary Artifact
//!
//! {T}: Add one mana of any color.
//! Battlefront — {T}: Choose a color. Add an amount of mana of that color equal to the number of
//! opponents you attacked this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheBeaconOfKahless
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted_of_one_color(Amount::Tally(
                Players::You,
                Tally::OpponentsAttacked,
                Span::ThisTurn,
            ))],
        ),
    ])
    .wordings(&[Wording::of(1).chooses_the_color()])
    .card();
