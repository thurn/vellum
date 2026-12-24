// Generated from the card store by `just card header`: notes go below the end marker.
//! Dundoolin Weaver {1}{G}
//! Creature — Kithkin Druid, 2/1
//!
//! When this creature enters, if you control three or more creatures, return target permanent card
//! from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 2a42ae9746c9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DundoolinWeaver
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(3),
        ))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
