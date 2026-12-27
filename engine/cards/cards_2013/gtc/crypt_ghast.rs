// Generated from the card store by `just card header`: notes go below the end marker.
//! Crypt Ghast {3}{B}
//! Creature — Spirit, 2/2
//!
//! Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and
//! you gain that much life.)
//! Whenever you tap a Swamp for mana, add an additional {B}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CryptGhast
    .abilities(&[
        Ability::EXTORT,
        Ability::mana_change(&ManaChange::adds(
            Tapped::Your(Filter::Subtype(Subtype::Swamp)),
            Added::Of(ManaSet::one(ManaColor::Black)),
        )),
    ])
    .card();
