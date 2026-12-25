// Generated from the card store by `just card header`: notes go below the end marker.
//! Order of the Mirror {1}{U}
//! Creature — Human Knight, 2/1
//!
//! {3}{W/P}: Transform this creature. Activate only as a sorcery. ({W/P} can be paid with either
//! {W} or 2 life.)
//!
//! Order of the Alabaster Host
//! Creature — Phyrexian Knight, 3/3
//!
//! Whenever this creature becomes blocked by a creature, the blocking creature gets -1/-1 until end
//! of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::OrderOfTheMirror,
    PrintedShape::OrderOfTheMirror,
    &[
        Printed::OrderOfTheMirror.abilities(&[Ability::activated(Cost::mana(mana("{3}{W/P}")))
            .as_a_sorcery()
            .effect(&transform(this()))]),
        Printed::OrderOfTheAlabasterHost.abilities(&[Ability::triggered(
            &const { Trigger::becomes_blocked_by(&Filter::Types(Types::CREATURE)) },
        )
        .effect(&modify(
            Objects::TriggeredOn,
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        ))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
