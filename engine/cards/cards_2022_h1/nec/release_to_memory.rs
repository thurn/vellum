// Generated from the card store by `just card header`: notes go below the end marker.
//! Release to Memory {3}{W}
//! Instant
//!
//! Exile target opponent's graveyard. For each creature card exiled this way, create a 1/1
//! colorless Spirit creature token.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Release to Memory
static SPIRIT: CardDef = Token::SpiritTokenC11.card();

pub static CARD: CardDef = Printed::ReleaseToMemory
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            exile(graveyard_of(&target_player())),
            create_tokens_arriving(
                you(),
                &SPIRIT,
                Amount::Count(&Objects::Matching(&Objects::ExiledThisWay, creature())),
                Arrival::NONE,
            ),
        ]))])
    .card()
    .creating(&[&SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
