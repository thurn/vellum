// Generated from the card store by `just card header`: notes go below the end marker.
//! Cephalid Inkmage {2}{U}
//! Creature — Octopus Wizard, 2/2
//!
//! When this creature enters, surveil 3. (Look at the top three cards of your library, then put any
//! number of them into your graveyard and the rest on top of your library in any order.)
//! Threshold — This creature can't be blocked as long as there are seven or more cards in your
//! graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THRESHOLD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

pub static CARD: CardDef = Printed::CephalidInkmage
    .abilities(&[
        when_enters(&surveil(you(), 3)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        })
        .only_if(&THRESHOLD),
    ])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .card();

