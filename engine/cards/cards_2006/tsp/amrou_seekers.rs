// Generated from the card store by `just card header`: notes go below the end marker.
//! Amrou Seekers {2}{W}
//! Creature — Kithkin Rebel, 2/2
//!
//! This creature can't be blocked except by artifact creatures and/or white creatures.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmrouSeekers
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::OnlyMatching(&Filter::AnyOf(&[
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ARTIFACT),
            ]),
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::WHITE),
            ]),
        ])),
    ))])
    .card();
