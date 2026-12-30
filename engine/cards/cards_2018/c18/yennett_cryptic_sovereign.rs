// Generated from the card store by `just card header`: notes go below the end marker.
//! Yennett, Cryptic Sovereign {2}{W}{U}{B}
//! Legendary Creature — Sphinx, 3/5
//!
//! Flying, vigilance, menace
//! Whenever Yennett attacks, reveal the top card of your library. You may cast it without paying
//! its mana cost if its mana value is odd. If you don't cast it, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ODD_REVEALED: Objects = matching(&Objects::Those, mana_value_odd());

pub static CARD: CardDef = Printed::YennettCrypticSovereign
    .keywords(
        Keywords::FLYING
            .union(Keywords::MENACE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[whenever_attacks(&sequence(&[
        reveal(top_of_library(&Players::You, 1)),
        may_cast_on(you(), ODD_REVEALED, &CastTerms::FREE),
        if_then(
            Condition::Not(&Condition::Did),
            &Effect::Draw {
                player: you(),
                count: Amount::Fixed(1),
            },
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
