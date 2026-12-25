// Generated from the card store by `just card header`: notes go below the end marker.
//! Whirler Virtuoso {1}{U}{R}
//! Creature — Vedalken Artificer, 2/3
//!
//! When this creature enters, you get {E}{E}{E} (three energy counters).
//! Pay {E}{E}{E}: Create a 1/1 colorless Thopter artifact creature token with flying.
// End of the generated card header.
// Provisional (unread dc8788a7f9ff, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Whirler Virtuoso
static THOPTER: CardDef = Token::ThopterTokenC.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::WhirlerVirtuoso
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 3)),
        Ability::activated(Cost::of_parts(&[CostPart::PayCounters(
            CounterKind::Energy,
            3,
        )]))
        .effect(&create_tokens(you(), &THOPTER, 1)),
    ])
    .card()
    .creating(&[&THOPTER]);
