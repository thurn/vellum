// Generated from the card store by `just card header`: notes go below the end marker.
//! Argothian Pixies {1}{G}
//! Creature — Faerie, 2/1
//!
//! This creature can't be blocked by artifact creatures.
//! Prevent all damage that would be dealt to this creature by artifact creatures.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::ArgothianPixies
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&Filter::Types(Types::ARTIFACT)),
        )),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                source: Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
                to: Some(Recipients::Permanents(Objects::This)),
                combat: None,
            }),
            rewrite: Rewrite::PreventAll,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
