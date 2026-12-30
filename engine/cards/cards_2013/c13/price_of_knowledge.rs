// Generated from the card store by `just card header`: notes go below the end marker.
//! Price of Knowledge {6}{B}
//! Enchantment
//!
//! Players have no maximum hand size.
//! At the beginning of each opponent's upkeep, this enchantment deals damage to that player equal
//! to the number of cards in that player's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PriceOfKnowledge
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent))
            .recipient_first()
            .effect(&Effect::DealDamage {
                to: Recipients::Players(that_player()),
                amount: Amount::Count(&hand_of(&Players::ThatPlayer)),
            }),
    ])
    .card();
