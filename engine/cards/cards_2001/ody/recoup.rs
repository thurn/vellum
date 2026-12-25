// Generated from the card store by `just card header`: notes go below the end marker.
//! Recoup {1}{R}
//! Sorcery
//!
//! Target sorcery card in your graveyard gains flashback until end of turn. The flashback cost is
//! equal to its mana cost. (Mana cost includes color.)
//! Flashback {3}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread b37d6d0b33d8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Recoup
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
        ))
        .effect(&gain_flashback(target()))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{R}"),
        parts: &[],
    }])
    .card();
