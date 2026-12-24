// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudspire Coordinator {R}{W}
//! Creature — Human Pilot, 3/1
//!
//! When this creature enters, scry 2.
//! {T}: Create X 1/1 colorless Pilot creature tokens, where X is the number of Mounts and/or
//! Vehicles that entered the battlefield under your control this turn. The tokens have "This token
//! saddles Mounts and crews Vehicles as though its power were 2 greater."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::PILOT;

/// "The number of Mounts and/or Vehicles that entered the battlefield under your control this
/// turn".
static ARRIVALS: Amount = Amount::Tally(
    Players::You,
    Tally::EnteredMatching(&Filter::AnyOf(&[
        Filter::Subtype(Subtype::Mount),
        Filter::Subtype(Subtype::Vehicle),
    ])),
    Span::ThisTurn,
);

pub static CARD: CardDef = Printed::CloudspireCoordinator
    .abilities(&[
        when_enters(&scry(you(), 2)),
        Ability::activated(Cost::TAP).effect(&create_tokens_arriving(
            you(),
            &PILOT,
            ARRIVALS,
            Arrival::NONE,
        )),
    ])
    .card()
    .creating(&[&PILOT]);
