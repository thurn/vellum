// Generated from the card store by `just card header`: notes go below the end marker.
//! Buried Ruin
//! Land
//!
//! {T}: Add {C}.
//! {2}, {T}, Sacrifice this land: Return target artifact card from your graveyard to your hand.
// End of the generated card header.
// Phase draft d58a45b57fde: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BuriedRuin
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
