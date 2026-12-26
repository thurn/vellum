// Generated from the card store by `just card header`: notes go below the end marker.
//! Chrome Replicator {5}
//! Artifact Creature — Construct, 4/4
//!
//! When this creature enters, if you control two or more nonland, nontoken permanents with the same
//! name as one another, create a 4/4 colorless Construct artifact creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CONSTRUCT: CardDef = Token::ConstructTokenC44.card();

/// "Nonland, nontoken permanents" you control.
const NONLAND_NONTOKEN: Filter = Filter::All(&[nonland(), nontoken(), yours()]);

pub static CARD: CardDef = Printed::ChromeReplicator
    .abilities(&[
        when_enters(&create_tokens(you(), &CONSTRUCT, 1)).only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                NONLAND_NONTOKEN,
                Filter::SharesNameWithAnother(&NONLAND_NONTOKEN),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(2),
        )),
    ])
    .card()
    .creating(&[&CONSTRUCT]);
