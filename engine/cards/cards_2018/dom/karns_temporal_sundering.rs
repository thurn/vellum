// Generated from the card store by `just card header`: notes go below the end marker.
//! Karn's Temporal Sundering {4}{U}{U}
//! Legendary Sorcery
//!
//! (You may cast a legendary sorcery only if you control a legendary creature or planeswalker.)
//! Target player takes an extra turn after this one. Return up to one target nonland permanent to
//! its owner's hand. Exile Karn's Temporal Sundering.
// End of the generated card header.
// Provisional (unread 83735fb684f6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KarnsTemporalSundering
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::player(),
            TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ),
        ])
        .effect(&sequence(&[
            extra_turn(target_player()),
            return_to_hand(nth_target(1)),
            exile(this()),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It), (1, Reference::Name)])])
    .card();
