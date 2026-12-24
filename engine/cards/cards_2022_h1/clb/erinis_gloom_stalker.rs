// Generated from the card store by `just card header`: notes go below the end marker.
//! Erinis, Gloom Stalker {2}{G}
//! Legendary Creature — Halfling Ranger, 3/3
//!
//! Deathtouch
//! Whenever Erinis attacks, return target land card from your graveyard to the battlefield.
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Phase draft e03c062c96b1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ErinisGloomStalker
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_battlefield(target())),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .card();
