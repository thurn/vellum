// Generated from the card store by `just card header`: notes go below the end marker.
//! Confidence from Strength {2}{G}
//! Sorcery
//!
//! Target creature gets +4/+4 and gains trample until end of turn. (It can deal excess combat
//! damage to the player or planeswalker it's attacking.)
// End of the generated card header.
// Provisional (unread 9bee3dfac38a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConfidenceFromStrength
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(4, 4),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
