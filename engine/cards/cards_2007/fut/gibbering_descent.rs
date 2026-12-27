// Generated from the card store by `just card header`: notes go below the end marker.
//! Gibbering Descent {4}{B}{B}
//! Enchantment
//!
//! At the beginning of each player's upkeep, that player loses 1 life and discards a card.
//! Hellbent — Skip your upkeep step if you have no cards in hand.
//! Madness {2}{B}{B} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GibberingDescent
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &sequence(&[lose_life(that_player(), 1), discard(that_player(), 1)]),
        ),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TakeStep(TurnStep::Upkeep),
            when: When::Never,
        })
        .only_if(&Condition::Compare(
            Amount::Count(&hand_of(&Players::You)),
            Comparison::Equal,
            Amount::Fixed(0),
        )),
        Ability::madness(),
    ])
    .flavor_words(&[FlavorWord::new(1, "Hellbent")])
    .casting(&[CastingOption::Madness(mana("{2}{B}{B}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
