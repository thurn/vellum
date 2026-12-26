// Generated from the card store by `just card header`: notes go below the end marker.
//! Zenith Seeker {3}{U}
//! Creature — Bird Wizard, 2/2
//!
//! Flying
//! Whenever you cycle or discard a card, target creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 203cc4f14d3d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZenithSeeker
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::discards(Players::You))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
