// Generated from the card store by `just card header`: notes go below the end marker.
//! Black Market Connections {2}{B}
//! Enchantment
//!
//! At the beginning of your first main phase, choose one or more —
//! • Sell Contraband — Create a Treasure token. You lose 1 life.
//! • Buy Information — Draw a card. You lose 2 life.
//! • Hire a Mercenary — Create a 3/2 colorless Shapeshifter creature token with changeling. You
//! lose 3 life. (It is every creature type.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

static SHAPESHIFTER: CardDef = Token::ShapeshifterToken
    .keywords(Keywords::CHANGELING)
    .card();

static DEALS: Modal = Modal::choose(
    ModeCount::range(1, 3),
    &[
        Mode::new(
            &sequence(&[create_tokens(you(), &TREASURE, 1), lose_life(you(), 1)]),
            &[],
        )
        .costed(ManaCost::NONE, Some("Sell Contraband")),
        Mode::new(&sequence(&[draw(you(), 1), lose_life(you(), 2)]), &[])
            .costed(ManaCost::NONE, Some("Buy Information")),
        Mode::new(
            &sequence(&[create_tokens(you(), &SHAPESHIFTER, 1), lose_life(you(), 3)]),
            &[],
        )
        .costed(ManaCost::NONE, Some("Hire a Mercenary")),
    ],
);

pub static CARD: CardDef = Printed::BlackMarketConnections
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You)).choosing(&DEALS),
    ])
    .card()
    .creating(&[&TREASURE, &SHAPESHIFTER]);
