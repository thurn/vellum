// Generated from the card store by `just card header`: notes go below the end marker.
//! Ultimate Magic: Holy {2}{W}
//! Instant
//!
//! Permanents you control gain indestructible until end of turn. If this spell was cast from exile,
//! prevent all damage that would be dealt to you this turn.
//! Foretell {2}{W} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UltimateMagicHoly
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            modify(
                permanents(yours()),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::CastFrom(Objects::This, Zone::Exile),
                &prevent_damage(
                    Recipients::Players(you()),
                    Prevention::All,
                    None,
                    PreventSide::To,
                    false,
                ),
            ),
        ])),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{2}{W}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
