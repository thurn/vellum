// Generated from the card store by `just card header`: notes go below the end marker.
//! Irascible Wolverine {2}{R}
//! Creature — Wolverine, 3/2
//!
//! When this creature enters, exile the top card of your library. Until end of turn, you may play
//! that card.
//! Plot {2}{R} (You may pay {2}{R} and exile this card from your hand. Cast it as a sorcery on a
//! later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IrascibleWolverine
    .abilities(&[
        when_enters(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
        Ability::plot(mana("{2}{R}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
