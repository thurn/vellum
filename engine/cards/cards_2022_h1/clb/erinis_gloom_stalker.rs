// Generated from the card store by `just card header`: notes go below the end marker.
//! Erinis, Gloom Stalker {2}{G}
//! Legendary Creature — Halfling Ranger, 3/3
//!
//! Deathtouch
//! Whenever Erinis attacks, return target land card from your graveyard to the battlefield.
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Provisional (unread e03c062c96b1, rulings, ui): `just set debt` says what is left to settle.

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
