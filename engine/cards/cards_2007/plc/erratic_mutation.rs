// Generated from the card store by `just card header`: notes go below the end marker.
//! Erratic Mutation {2}{U}
//! Instant
//!
//! Choose target creature. Reveal cards from the top of your library until you reveal a nonland
//! card. That creature gets +X/-X until end of turn, where X is that card's mana value. Put all
//! cards revealed this way on the bottom of your library in any order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const X: Amount = Amount::ManaValue(Objects::LastOfThose);

pub static CARD: CardDef = Printed::ErraticMutation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            reveal_until(you(), nonland()),
            modify(
                target(),
                &[Modification::ModifyPtBy {
                    power: &X,
                    toughness: &X,
                    signs: PtSigns::PlusMinus,
                }],
                Duration::EndOfTurn,
            ),
            put_into_library(
                Objects::RevealedBy(&Players::You),
                LibraryPosition::BottomAnyOrder,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
