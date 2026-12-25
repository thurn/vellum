// Generated from the card store by `just card header`: notes go below the end marker.
//! Blind Obedience {1}{W}
//! Enchantment
//!
//! Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and
//! you gain that much life.)
//! Artifacts and creatures your opponents control enter tapped.
// End of the generated card header.
// Provisional (unread c75817116aad, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlindObedience
    .abilities(&[
        Ability::EXTORT,
        Ability::replacing(&Replacement::enter_tapped(&Filter::All(&[
            Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
            Filter::Whose(&Players::EachOpponent),
        ]))),
    ])
    .card();
