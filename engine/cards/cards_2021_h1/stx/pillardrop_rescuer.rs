// Generated from the card store by `just card header`: notes go below the end marker.
//! Pillardrop Rescuer {4}{W}
//! Creature — Spirit Cleric, 2/2
//!
//! Flying
//! When this creature enters, return target creature card with mana value 3 or less from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (unread 5300d049c914, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PillardropRescuer
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                mana_value_at_most(3),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
