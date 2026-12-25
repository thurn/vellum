// Generated from the card store by `just card header`: notes go below the end marker.
//! Restoration Gearsmith {2}{W}{B}
//! Creature — Human Artificer, 3/3
//!
//! When this creature enters, return target artifact or creature card from your graveyard to your
//! hand.
// End of the generated card header.
// Provisional (unread 5b92dcf0715b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RestorationGearsmith
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
