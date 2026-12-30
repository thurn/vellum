// Generated from the card store by `just card header`: notes go below the end marker.
//! Battle Angels of Tyr {2}{W}{W}
//! Creature — Angel Knight, 4/4
//!
//! Flying, myriad
//! Whenever this creature deals combat damage to a player, draw a card if that player has more
//! cards in hand than each other player. Then you create a Treasure token if that player controls
//! more lands than each other player. Then you gain 3 life if that player has more life than each
//! other player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
use vellum_card::phrases::{HOLDS_MOST_CARDS, HOLDS_MOST_LIFE};

const LANDS: Amount = Amount::Count(&permanents(Filter::All(&[land(), yours()])));

/// A player controls more lands than each other player, read with that player as "you".
const HOLDS_MOST_LANDS: Condition = Condition::Compare(
    LANDS,
    Comparison::MoreThan,
    Amount::Most(Players::EachOther(&Players::You), &LANDS),
);

const fn that_player_is(condition: &'static Condition) -> Condition {
    Condition::Compare(
        Amount::PlayersWho(Players::ThatPlayer, condition),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )
}

pub static CARD: CardDef = Printed::BattleAngelsOfTyr
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::myriad(),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            if_then(that_player_is(&HOLDS_MOST_CARDS), &draw(you(), 1)),
            if_then(
                that_player_is(&HOLDS_MOST_LANDS),
                &create_tokens(you(), &TREASURE, 1),
            ),
            if_then(that_player_is(&HOLDS_MOST_LIFE), &gain_life(you(), 3)),
        ])),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::TREASURE_TOKEN;

    const ANGELS: &str = Card::BattleAngelsOfTyr;
    const CONCENTRATE: &str = Card::Concentrate;

    const fn attack(name: &'static str) -> Scenario {
        Scenario::new(name)
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
    }

    pub const SCENARIOS: &[Scenario] = &[
        // After 4 damage both players are at 20, and each holds one card and controls one land.
        attack("A tie for cards, lands or life gives nothing")
            .interaction(&[CONCENTRATE])
            .life(P1, 24)
            .hand(P0, &[CONCENTRATE])
            .hand(P1, &[Card::Island])
            .battlefield(P0, &[ANGELS, Card::Plains])
            .battlefield(P1, &[Card::Plains])
            .actions(&[
                ME.attacks_with(ANGELS),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
                ME.controls(TREASURE_TOKEN, 0),
                ME.life(20),
            ]),
        attack("A player ahead in all three gives all three rewards")
            .life(P1, 30)
            .battlefield(P0, &[ANGELS])
            .hand(P1, &[Card::Island])
            .battlefield(P1, &[Card::Plains])
            .actions(&[
                ME.attacks_with(ANGELS),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
                ME.controls(TREASURE_TOKEN, 1),
                ME.life(23),
            ]),
    ];
}
