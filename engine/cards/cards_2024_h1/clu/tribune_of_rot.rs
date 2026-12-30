// Generated from the card store by `just card header`: notes go below the end marker.
//! Tribune of Rot {1}{B/G}{B/G}
//! Creature — Elf Shaman, 3/3
//!
//! Whenever this creature attacks, mill two cards. For each creature card milled this way, create a
//! 1/1 green Saproling creature token.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Tribune of Rot
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::TribuneOfRot
    .abilities(&[whenever_attacks(&sequence(&[
        mill(you(), 2),
        create_tokens_arriving(
            you(),
            &SAPROLING,
            Amount::Count(&Objects::Matching(
                &Objects::Those,
                Filter::Types(Types::CREATURE),
            )),
            Arrival::NONE,
        ),
    ]))])
    .card()
    .creating(&[&SAPROLING]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
