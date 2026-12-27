// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonmist {1}{G}
//! Instant
//!
//! Transform all Humans. Prevent all combat damage that would be dealt this turn by creatures other
//! than Werewolves and Wolves. (Only double-faced cards can be transformed.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NEITHER_WEREWOLF_NOR_WOLF: Filter = Filter::Not(&Filter::AnyOf(&[
    Filter::Subtype(Subtype::Werewolf),
    Filter::Subtype(Subtype::Wolf),
]));

pub static CARD: CardDef = Printed::Moonmist
    .abilities(&[Ability::spell().effect(&sequence(&[
        transform(permanents(Filter::Subtype(Subtype::Human))),
        prevent_damage(
            Recipients::Permanents(permanents(Filter::All(&[
                creature(),
                NEITHER_WEREWOLF_NOR_WOLF,
            ]))),
            Prevention::All,
            None,
            PreventSide::By,
            true,
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
