// Generated from the card store by `just card header`: notes go below the end marker.
//! Wort, Boggart Auntie {2}{B}{R}
//! Legendary Creature — Goblin Shaman, 3/3
//!
//! Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
//! At the beginning of your upkeep, you may return target Goblin card from your graveyard to your
//! hand.
// End of the generated card header.
// Provisional (unread e03b7504ef72, rulings, ui): `just set debt` says what is left to settle.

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
