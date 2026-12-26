// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Traprunner {3}{R}
//! Creature — Goblin, 4/2
//!
//! Whenever this creature attacks, flip three coins. For each flip you win, create a 1/1 red Goblin
//! creature token that's tapped and attacking.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Goblin Traprunner
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::GoblinTraprunner
    .abilities(&[whenever_attacks(&Effect::flip_coins(&CoinFlips::exactly(
        3,
        &create_tokens_arriving(
            you(),
            &GOBLIN,
            Amount::ThatMany,
            Arrival::attacking(each_opponent()),
        ),
    )))])
    .card()
    .creating(&[&GOBLIN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TRAPRUNNER: &str = Card::GoblinTraprunner;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("each flip won makes a Goblin that is tapped and attacking")
                .seed(0)
                .at(1, P0, TurnStep::BeginningOfCombat)
                .battlefield(P0, &[TRAPRUNNER])
                .hand(P1, &[Card::Forest])
                .actions(&[
                    ME.attacks_with(TRAPRUNNER),
                    Resolve,
                    ME.attacking("Goblin Token", 2),
                    ME.tapped("Goblin Token", 2),
                ]),
        ];
}
