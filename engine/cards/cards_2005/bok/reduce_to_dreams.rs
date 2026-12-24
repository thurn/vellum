// Generated from the card store by `just card header`: notes go below the end marker.
//! Reduce to Dreams {3}{U}{U}
//! Sorcery
//!
//! Return all artifacts and enchantments to their owners' hands.
// End of the generated card header.
// Provisional (unread 293e6cc39f22, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReduceToDreams
    .abilities(&[
        Ability::spell().effect(&return_to_hand(permanents(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::ENCHANTMENT),
        ])))),
    ])
    .card();
