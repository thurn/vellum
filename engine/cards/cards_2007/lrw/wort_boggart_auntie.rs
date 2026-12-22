// Generated from the card store by `just card header`: notes go below the end marker.
//! Wort, Boggart Auntie {2}{B}{R}
//! Legendary Creature — Goblin Shaman, 3/3
//!
//! Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
//! At the beginning of your upkeep, you may return target Goblin card from your graveyard to your
//! hand.
// End of the generated card header.
// Phase draft e03b7504ef72: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WortBoggartAuntie
    .keywords(Keywords::FEAR)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Subtype(Subtype::Goblin),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&may(you(), &return_to_hand(target()))),
    ])
    .card();
