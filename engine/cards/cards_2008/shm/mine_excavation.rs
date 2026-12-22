// Generated from the card store by `just card header`: notes go below the end marker.
//! Mine Excavation {1}{W}
//! Sorcery
//!
//! Return target artifact or enchantment card from a graveyard to its owner's hand.
//! Conspire (As you cast this spell, you may tap two untapped creatures you control that share a
//! color with it. When you do, copy it and you may choose a new target for the copy.)
// End of the generated card header.
// Phase draft ee5d02ae75a1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MineExcavation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .casting(&[CastingOption::Conspire])
    .card();
