// Generated from the card store by `just card header`: notes go below the end marker.
//! Mine Excavation {1}{W}
//! Sorcery
//!
//! Return target artifact or enchantment card from a graveyard to its owner's hand.
//! Conspire (As you cast this spell, you may tap two untapped creatures you control that share a
//! color with it. When you do, copy it and you may choose a new target for the copy.)
// End of the generated card header.
// Provisional (unread ee5d02ae75a1, rulings, ui): `just set debt` says what is left to settle.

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
