// Generated from the card store by `just card header`: notes go below the end marker.
//! Open the Vaults {4}{W}{W}
//! Sorcery
//!
//! Return all artifact and enchantment cards from all graveyards to the battlefield under their
//! owners' control. (Auras with nothing to enchant remain in graveyards.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OpenTheVaults
    .abilities(&[
        Ability::spell().effect(&return_to_battlefield(Objects::All {
            zone: Zone::Graveyard,
            filter: Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        })),
    ])
    .card();
