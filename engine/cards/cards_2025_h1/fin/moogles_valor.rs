// Generated from the card store by `just card header`: notes go below the end marker.
//! Moogles' Valor {3}{W}{W}
//! Instant
//!
//! For each creature you control, create a 1/2 white Moogle creature token with lifelink. Then
//! creatures you control gain indestructible until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MOOGLE: CardDef = Token::MoogleToken.keywords(Keywords::LIFELINK).card();

pub static CARD: CardDef = Printed::MooglesValor
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens_arriving(
            you(),
            &MOOGLE,
            Amount::Count(&permanents(creature_you_control())),
            Arrival::NONE,
        ),
        modify(
            permanents(creature_you_control()),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card()
    .creating(&[&MOOGLE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
