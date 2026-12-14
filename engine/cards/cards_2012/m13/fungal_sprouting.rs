// Generated from the card store by `just card header`: notes go below the end marker.
//! Fungal Sprouting {3}{G}
//! Sorcery
//!
//! Create X 1/1 green Saproling creature tokens, where X is the greatest power among creatures you
//! control.
// End of the generated card header.

use crate::prelude::*;

/// The 1/1 green Saproling creature token.
pub static SAPROLING: CardDef = Token::SaprolingToken.card();

const CREATURES_YOU_CONTROL: Objects = permanents(Filter::All(&[creature(), yours()]));

pub static CARD: CardDef = Printed::FungalSprouting
    .abilities(&[Ability::spell().effect(&Effect::CreateTokens {
        player: you(),
        token: &SAPROLING,
        count: Amount::Greatest(Stat::Power, &CREATURES_YOU_CONTROL),
        arrival: Arrival::NONE,
    })])
    .card()
    .creating(&[&SAPROLING]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
