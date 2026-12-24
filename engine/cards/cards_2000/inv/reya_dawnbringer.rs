// Generated from the card store by `just card header`: notes go below the end marker.
//! Reya Dawnbringer {6}{W}{W}{W}
//! Legendary Creature — Angel, 4/6
//!
//! Flying
//! At the beginning of your upkeep, you may return target creature card from your graveyard to the
//! battlefield.
// End of the generated card header.
// Provisional (unread 18cd21fe68a8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReyaDawnbringer
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&may(you(), &return_to_battlefield(target()))),
    ])
    .card();
