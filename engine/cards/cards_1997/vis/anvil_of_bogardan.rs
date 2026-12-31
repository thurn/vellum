// Generated from the card store by `just card header`: notes go below the end marker.
//! Anvil of Bogardan {2}
//! Artifact
//!
//! Players have no maximum hand size.
//! At the beginning of each player's draw step, that player draws an additional card, then discards
//! a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnvilOfBogardan
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Draw, Players::EachPlayer)).effect(&sequence(
            &[draw(that_player(), 1), discard(that_player(), 1)],
        )),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
