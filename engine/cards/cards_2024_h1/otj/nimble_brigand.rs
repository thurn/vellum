// Generated from the card store by `just card header`: notes go below the end marker.
//! Nimble Brigand {2}{U}
//! Creature — Human Rogue, 1/3
//!
//! This creature can't be blocked if you've committed a crime this turn. (Targeting opponents,
//! anything they control, and/or cards in their graveyards is a crime.)
//! Whenever this creature deals combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You've committed a crime this turn".
const COMMITTED_A_CRIME: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::Crimes, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::NimbleBrigand
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        })
        .only_if(&COMMITTED_A_CRIME),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
