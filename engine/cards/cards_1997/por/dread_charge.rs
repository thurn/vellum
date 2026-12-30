// Generated from the card store by `just card header`: notes go below the end marker.
//! Dread Charge {3}{B}
//! Sorcery
//!
//! Black creatures you control can't be blocked this turn except by black creatures.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BLACK_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Colors(Colors::BLACK),
]);

pub static CARD: CardDef = Printed::DreadCharge
    .abilities(&[Ability::spell().effect(&change_rule(
        &blocked_by(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::BLACK),
                Filter::Whose(&Players::You),
            ])),
            BlockedBy::OnlyMatching(&BLACK_CREATURE),
        ),
        Duration::EndOfTurn,
    ))])
    .card();
