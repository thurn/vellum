// Generated from the card store by `just card header`: notes go below the end marker.
//! Glyph of Doom {B}
//! Instant
//!
//! Choose target Wall creature. At this turn's next end of combat, destroy all creatures that were
//! blocked by that creature this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlyphOfDoom
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Wall),
            ])))
            .effect(&delay_with(1, target())),
        Ability::triggered(
            &Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next_this_turn(),
        )
        // An attacking creature never blocked this turn, and a creature that blocked the Wall did.
        .effect(&destroy(matching(
            &Objects::BlockedOrWasBlockedByThisTurn(&carried_object()),
            Filter::Not(&Filter::BlockedThisTurn),
        ))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
