// Generated from the card store by `just card header`: notes go below the end marker.
//! Locke, Treasure Hunter {1}{B}{R}
//! Legendary Creature — Human Rogue, 2/3
//!
//! Locke can't be blocked by creatures with greater power.
//! Mug — Whenever Locke attacks, each player mills a card. If a land card was milled this way,
//! create a Treasure token. Until end of turn, you may cast a spell from among those cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::LockeTreasureHunter
    .abilities(&[
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::GreaterPower)),
        whenever_attacks(&sequence(&[
            mill(each_player(), 1),
            if_then(
                Condition::Compare(
                    Amount::Count(&matching(&Objects::Milled, Filter::Types(Types::LAND))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &create_tokens(you(), &TREASURE, 1),
            ),
            permit_cast(
                you(),
                Objects::Milled,
                Duration::EndOfTurn,
                CastTerms::PLAIN.once(),
            ),
        ])),
    ])
    .flavor_words(&[FlavorWord::new(1, "Mug")])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
