// Generated from the card store by `just card header`: notes go below the end marker.
//! Scour {2}{W}{W}
//! Instant
//!
//! Exile target enchantment. Search its controller's graveyard, hand, and library for all cards
//! with the same name as that enchantment and exile them. Then that player shuffles.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Scour
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT)))
        .effect(&sequence(&[
            exile(target()),
            search_zones(
                you(),
                &Players::ControllerOf(target()),
                &[Zone::Graveyard, Zone::Hand, Zone::Library],
                Filter::SameNameAs(&target()),
                Found::ExileAll,
            ),
        ]))])
    .card();
