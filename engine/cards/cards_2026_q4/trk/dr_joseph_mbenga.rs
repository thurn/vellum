// Generated from the card store by `just card header`: notes go below the end marker.
//! Dr. Joseph M'Benga {2}{G}{G}
//! Legendary Creature — Human Doctor, 3/3
//!
//! Other creatures you control with counters on them have hexproof.
//! If you would put one or more counters on a creature you control, put twice that many of each of
//! those kinds of counters on that creature instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TWICE: Replacement = Replacement::any_counters_you_put_on(
    &Filter::All(&[creature(), yours()]),
    Rewrite::Multiply(2),
);

pub static CARD: CardDef = Printed::DrJosephMbenga
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                creature(),
                yours(),
                with_any_counter(),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::replacing(&TWICE),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
