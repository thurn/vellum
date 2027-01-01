// Generated from the card store by `just card header`: notes go below the end marker.
//! Marina Vendrell's Grimoire {5}{U}
//! Legendary Artifact — Book
//!
//! When Marina Vendrell's Grimoire enters, if you cast it, draw five cards.
//! You have no maximum hand size and don't lose the game for having 0 or less life.
//! Whenever you gain life, draw that many cards.
//! Whenever you lose life, discard that many cards. Then if you have no cards in hand, you lose the
//! game.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// One discard for each loss of life, then the check of the hand.
static LOSE_YOUR_HAND: Effect = sequence(&[
    Effect::Discard {
        player: you(),
        count: Amount::Carried,
    },
    if_then(
        Condition::Compare(
            Amount::Count(&hand_of(&Players::You)),
            Comparison::Equal,
            Amount::Fixed(0),
        ),
        &Effect::Turn(TurnEffect::LoseGame(you())),
    ),
]);

pub static CARD: CardDef = Printed::MarinaVendrellsGrimoire
    .abilities(&[
        when_enters(&draw(you(), 5)).only_if(&Condition::Cast(Objects::This)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(
                PlayerRules::NO_MAXIMUM_HAND_SIZE.union(PlayerRules::DONT_LOSE_AT_ZERO_LIFE),
            ),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&Effect::Draw {
            player: you(),
            count: Amount::Carried,
        }),
        Ability::triggered(&Trigger::loses_life(Players::You)).effect(&LOSE_YOUR_HAND),
    ])
    .card();
