// Generated from the card store by `just card header`: notes go below the end marker.
//! Sokenzan Renegade {2}{R}
//! Creature — Ogre Samurai Mercenary, 3/3
//!
//! Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
//! At the beginning of your upkeep, if a player has more cards in hand than each other player, the
//! player who has the most cards in hand gains control of this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::phrases::{A_PLAYER_HAS_MOST_CARDS, THE_PLAYER_WITH_MOST_CARDS};

pub static CARD: CardDef = Printed::SokenzanRenegade
    .abilities(&[
        Ability::bushido(1),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&A_PLAYER_HAS_MOST_CARDS)
            .effect(&modify(
                this(),
                &[Modification::ControlBy(&THE_PLAYER_WITH_MOST_CARDS)],
                Duration::Indefinite,
            )),
    ])
    .card();
