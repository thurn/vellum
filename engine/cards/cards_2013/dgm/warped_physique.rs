// Generated from the card store by `just card header`: notes go below the end marker.
//! Warped Physique {U}{B}
//! Instant
//!
//! Target creature gets +X/-X until end of turn, where X is the number of cards in your hand.
// End of the generated card header.
// Provisional (unread 750f8324a170, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarpedPhysique
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::pt_by(
                &Amount::Count(&hand_of(&Players::You)),
                &Amount::Count(&hand_of(&Players::You)),
                PtSigns::PlusMinus,
            )],
            Duration::EndOfTurn,
        ))])
    .card();
