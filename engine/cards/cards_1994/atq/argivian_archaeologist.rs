// Generated from the card store by `just card header`: notes go below the end marker.
//! Argivian Archaeologist {1}{W}{W}
//! Creature — Human Artificer, 1/1
//!
//! {W}{W}, {T}: Return target artifact card from your graveyard to your hand.
// End of the generated card header.
// Phase draft d86d0ae8c4a7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArgivianArchaeologist
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
