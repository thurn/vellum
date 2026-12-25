// Generated from the card store by `just card header`: notes go below the end marker.
//! Replicator {2}
//! Artifact
//!
//! When this artifact enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this
//! token: You gain 3 life.")
//! {2}, {T}: Create a tapped token that's a copy of target token you control.
// End of the generated card header.
// Provisional (unread 75a05c90804f, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::Replicator
    .abilities(&[
        when_enters(&create_tokens(you(), &FOOD, 1)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Whose(&Players::You), Filter::Token]),
            ))
            .effect(&create_copies_arriving(
                you(),
                target(),
                Amount::Fixed(1),
                None,
                &Arrival::TAPPED,
            )),
    ])
    .card()
    .creating(&[&FOOD]);
