// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectral Shepherd {2}{W}
//! Creature — Spirit, 2/2
//!
//! Flying
//! {1}{U}: Return target Spirit you control to its owner's hand.
// End of the generated card header.
// Provisional (unread b30da67a2d4f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpectralShepherd
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{U}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Subtype(Subtype::Spirit),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
