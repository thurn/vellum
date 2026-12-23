// Generated from the card store by `just card header`: notes go below the end marker.
//! Divert Disaster {1}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {2}. If they do, you create a Lander token.
//! (It's an artifact with "{2}, {T}, Sacrifice this token: Search your library for a basic land
//! card, put it onto the battlefield tapped, then shuffle.")
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::LANDER;

pub static CARD: CardDef = Printed::DivertDisaster
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            unless_its_controller_pays(&counter(target()), mana("{2}")),
            if_then(Condition::Did, &create_tokens(you(), &LANDER, 1)),
        ]))])
    .card()
    .creating(&[&LANDER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
