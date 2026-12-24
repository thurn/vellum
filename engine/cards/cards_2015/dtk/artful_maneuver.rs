// Generated from the card store by `just card header`: notes go below the end marker.
//! Artful Maneuver {1}{W}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn.
//! Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of
//! your next upkeep, you may cast this card from exile without paying its mana cost.)
// End of the generated card header.
// Provisional (unread 220d00309d43, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArtfulManeuver
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
        Ability::rebound(),
    ])
    .card();
