// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Shrine {1}{W}{W}
//! Enchantment
//!
//! Whenever a player casts a spell, that player gains X life, where X is the number of cards in all
//! graveyards with the same name as that spell.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SAME_NAMED: Amount = Amount::Count(&cards_in(
    Zone::Graveyard,
    &Players::EachPlayer,
    Filter::SameNameAs(&Objects::TriggeredOn),
));

pub static CARD: CardDef = Printed::AvenShrine
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachPlayer, Filter::Any))
            .where_x()
            .effect(&Effect::GainLife {
                player: that_player(),
                amount: SAME_NAMED,
            }),
    ])
    .card();
