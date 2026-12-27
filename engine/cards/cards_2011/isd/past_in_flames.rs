// Generated from the card store by `just card header`: notes go below the end marker.
//! Past in Flames {3}{R}
//! Sorcery
//!
//! Each instant and sorcery card in your graveyard gains flashback until end of turn. The flashback
//! cost is equal to its mana cost.
//! Flashback {4}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PastInFlames
    .abilities(&[Ability::spell().effect(&gain_flashback(Objects::All {
        zone: Zone::Graveyard,
        filter: Filter::All(&[instant_or_sorcery(), Filter::Whose(&Players::You)]),
    }))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .casting(&[CastingOption::Flashback {
        cost: mana("{4}{R}"),
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
