// Generated from the card store by `just card header`: notes go below the end marker.
//! Returned Pastcaller {3}{R}{R/W}{W}
//! Creature — Spirit Cleric, 4/2
//!
//! Flying
//! When this creature enters, return target Spirit, instant, or sorcery card from your graveyard to
//! your hand.
// End of the generated card header.
// Provisional (unread f85c8e8ece51, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReturnedPastcaller
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Subtype(Subtype::Spirit),
                    Filter::Whose(&Players::You),
                ]),
                Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
