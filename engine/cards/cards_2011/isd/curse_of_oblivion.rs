// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Oblivion {3}{B}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! At the beginning of enchanted player's upkeep, that player exiles two cards from their
//! graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CurseOfOblivion
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::Enchanted)).effect(&sequence(
            &[
                choose_cards_among(
                    that_player(),
                    cards_in(Zone::Graveyard, &Players::ThatPlayer, Filter::Any),
                    2,
                ),
                exile(those()),
            ],
        )),
    ])
    .card();
