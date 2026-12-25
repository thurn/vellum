// Generated from the card store by `just card header`: notes go below the end marker.
//! Ragamuffin Raptor {4}{G}
//! Creature — Dinosaur, 4/3
//!
//! When this creature enters, return up to one target creature or Food card from your graveyard to
//! your hand.
// End of the generated card header.
// Provisional (unread ffc58ce3dc47, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RagamuffinRaptor
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Subtype(Subtype::Food), Filter::Whose(&Players::You)]),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
