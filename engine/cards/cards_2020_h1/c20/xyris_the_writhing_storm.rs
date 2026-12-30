// Generated from the card store by `just card header`: notes go below the end marker.
//! Xyris, the Writhing Storm {2}{G}{U}{R}
//! Legendary Creature — Snake Leviathan, 3/5
//!
//! Flying
//! Whenever an opponent draws a card except the first one they draw in each of their draw steps,
//! create a 1/1 green Snake creature token.
//! Whenever Xyris deals combat damage to a player, you and that player each draw that many cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SNAKE: CardDef = Token::SnakeToken.card();

/// "That many" is the damage for both players, however many cards the first of them could draw.
const DAMAGE: Amount = Amount::Carried;

pub static CARD: CardDef = Printed::XyrisTheWrithingStorm
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::draws(each_opponent()).except_first_in_draw_step())
            .effect(&create_tokens(you(), &SNAKE, 1)),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            Effect::Draw {
                player: you(),
                count: DAMAGE,
            },
            Effect::Draw {
                player: Players::ThatPlayer,
                count: DAMAGE,
            },
        ])),
    ])
    .card()
    .creating(&[&SNAKE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const XYRIS: &str = Card::XyrisTheWrithingStorm;

    /// Xyris deals 3 damage as it attacks.
    const ATTACK: Scenario = Scenario::setup().battlefield(P0, &[XYRIS]);

    pub const SCENARIOS: &[Scenario] = &[
        ATTACK
            .titled("both players draw as many cards as the damage dealt")
            .library(P0, &[Card::Island; 4])
            .library(P1, &[Card::Swamp; 4])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(XYRIS),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(17),
                ME.has(Zone::Hand, Card::Island, 3),
                THEM.has(Zone::Hand, Card::Swamp, 3),
                ME.controls("Snake Token", 3),
            ]),
        // Each library has one card, and each player still draws for all of the damage.
        ATTACK
            .titled("both players lose together where the damage is more than either library")
            .library(P0, &[Card::Island])
            .library(P1, &[Card::Swamp])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(XYRIS),
                ends_in_draw(),
            ]),
    ];
}
