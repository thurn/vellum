// Generated from the card store by `just card header`: notes go below the end marker.
//! Disturbing Plot {1}{B}
//! Sorcery
//!
//! Return target creature card from a graveyard to its owner's hand.
//! Conspire (As you cast this spell, you may tap two untapped creatures you control that share a
//! color with it. When you do, copy it and you may choose a new target for the copy.)
// End of the generated card header.
// Provisional (unread 63d437dca5c0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DisturbingPlot
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&return_to_hand(target()))])
    .casting(&[CastingOption::Conspire])
    .card();
