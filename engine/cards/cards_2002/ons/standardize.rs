// Generated from the card store by `just card header`: notes go below the end marker.
//! Standardize {U}{U}
//! Instant
//!
//! Choose a creature type other than Wall. Each creature becomes that type until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NOT_WALL: &Filter = &Filter::Not(&Filter::Subtype(Subtype::Wall));

pub static CARD: CardDef = Printed::Standardize
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_creature_type_among(you(), NOT_WALL),
        modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::Chosen {
                kind: ChosenKind::CreatureType,
                set: true,
            }],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
