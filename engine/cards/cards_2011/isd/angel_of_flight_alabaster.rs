// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel of Flight Alabaster {4}{W}
//! Creature — Angel, 4/4
//!
//! Flying
//! At the beginning of your upkeep, return target Spirit card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 28306e688b82, rulings, ui): `just set debt` says what is left to settle.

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
