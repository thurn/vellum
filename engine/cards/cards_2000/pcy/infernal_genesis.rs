// Generated from the card store by `just card header`: notes go below the end marker.
//! Infernal Genesis {4}{B}{B}
//! Enchantment
//!
//! At the beginning of each player's upkeep, that player mills a card. Then they create X 1/1 black
//! Minion creature tokens, where X is the milled card's mana value.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MINION: CardDef = Token::MinionToken.card();

pub static CARD: CardDef = Printed::InfernalGenesis
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .where_x()
            .effect(&sequence(&[
                mill(that_player(), 1),
                create_tokens_arriving(
                    that_player(),
                    &MINION,
                    Amount::ManaValue(those()),
                    Arrival::NONE,
                ),
            ])),
    ])
    .card()
    .creating(&[&MINION]);
