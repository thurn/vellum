// Generated from the card store by `just card header`: notes go below the end marker.
//! Salvage Scout {W}
//! Creature — Human Scout, 1/1
//!
//! {W}, Sacrifice this creature: Return target artifact card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 1340b4731c26: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SalvageScout
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
