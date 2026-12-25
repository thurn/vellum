// Generated from the card store by `just card header`: notes go below the end marker.
//! Scuzzback Scrounger {1}{R}
//! Creature — Goblin Warrior, 3/2
//!
//! At the beginning of your first main phase, you may blight 1. If you do, create a Treasure token.
//! (To blight 1, put a -1/-1 counter on a creature you control. A Treasure token is an artifact
//! with "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (unread 72bfa4668069, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::ScuzzbackScrounger
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You)).effect(
            &sequence(&[
                may(
                    you(),
                    &Effect::Keyword(&KeywordEffect::Blight {
                        player: Players::You,
                        count: Amount::Fixed(1),
                    }),
                ),
                if_then(Condition::Did, &create_tokens(you(), &TREASURE, 1)),
            ]),
        ),
    ])
    .card()
    .creating(&[&TREASURE]);
