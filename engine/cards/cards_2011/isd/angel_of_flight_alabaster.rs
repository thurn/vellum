// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel of Flight Alabaster {4}{W}
//! Creature — Angel, 4/4
//!
//! Flying
//! At the beginning of your upkeep, return target Spirit card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 28306e688b82: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelOfFlightAlabaster
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Subtype(Subtype::Spirit),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
