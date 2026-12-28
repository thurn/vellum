// Generated from the card store by `just card header`: notes go below the end marker.
//! Cabal Shrine {1}{B}{B}
//! Enchantment
//!
//! Whenever a player casts a spell, that player discards X cards, where X is the number of cards in
//! all graveyards with the same name as that spell.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SAME_NAMED: Amount = Amount::Count(&cards_in(
    Zone::Graveyard,
    &Players::EachPlayer,
    Filter::SameNameAs(&Objects::TriggeredOn),
));

pub static CARD: CardDef = Printed::CabalShrine
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachPlayer, Filter::Any))
            .where_x()
            .effect(&Effect::Discard {
                player: that_player(),
                count: SAME_NAMED,
            }),
    ])
    .card();
