// Generated from the card store by `just card header`: notes go below the end marker.
//! March of Souls {4}{W}
//! Sorcery
//!
//! Destroy all creatures. They can't be regenerated. For each creature destroyed this way, its
//! controller creates a 1/1 white Spirit creature token with flying.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::MarchOfSouls
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy_without_regeneration(permanents(creature())),
        create_tokens_arriving(
            each_player(),
            &SPIRIT,
            Amount::ThoseOf(that_player()),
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
