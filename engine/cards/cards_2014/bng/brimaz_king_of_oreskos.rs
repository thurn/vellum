// Generated from the card store by `just card header`: notes go below the end marker.
//! Brimaz, King of Oreskos {1}{W}{W}
//! Legendary Creature — Cat Soldier, 3/4
//!
//! Vigilance
//! Whenever Brimaz attacks, create a 1/1 white Cat Soldier creature token with vigilance that's
//! attacking.
//! Whenever Brimaz blocks a creature, create a 1/1 white Cat Soldier creature token with vigilance
//! that's blocking that creature.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Brimaz, King of Oreskos
static CAT_SOLDIER: CardDef = Token::CatSoldierToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::BrimazKingOfOreskos
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        whenever_attacks(&create_tokens_arriving(
            you(),
            &CAT_SOLDIER,
            Amount::Fixed(1),
            Arrival {
                attacking: Arrival::attacking(Players::EachOpponent).attacking,
                ..Arrival::NONE
            },
        )),
        Ability::triggered(&const { Trigger::blocks_a(&Filter::Types(Types::CREATURE)) }).effect(
            &create_tokens_blocking(you(), &CAT_SOLDIER, Amount::Fixed(1), Objects::TriggeredOn),
        ),
    ])
    .card()
    .creating(&[&CAT_SOLDIER]);
