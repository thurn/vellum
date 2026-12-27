// Generated from the card store by `just card header`: notes go below the end marker.
//! Akroan Horse {4}
//! Artifact Creature — Horse, 0/4
//!
//! Defender
//! When this creature enters, an opponent gains control of it.
//! At the beginning of your upkeep, each opponent creates a 1/1 white Soldier creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Akroan Horse
static SOLDIER: CardDef = Token::SoldierTokenW.card();

pub static CARD: CardDef =
    Printed::AkroanHorse
        .keywords(Keywords::DEFENDER)
        .abilities(&[
            when_enters(&sequence(&[
                choose_value(you(), ChosenKind::Opponent),
                modify(
                    this(),
                    &[Modification::ControlBy(&Players::Chosen)],
                    Duration::Indefinite,
                ),
            ])),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&create_tokens(each_opponent(), &SOLDIER, 1)),
        ])
        .card()
        .creating(&[&SOLDIER]);
