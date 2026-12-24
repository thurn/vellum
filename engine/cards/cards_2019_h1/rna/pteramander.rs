// Generated from the card store by `just card header`: notes go below the end marker.
//! Pteramander {U}
//! Creature — Salamander Drake, 1/1
//!
//! Flying
//! {7}{U}: Adapt 4. This ability costs {1} less to activate for each instant and sorcery card in
//! your graveyard. (If this creature has no +1/+1 counters on it, put four +1/+1 counters on it.)
// End of the generated card header.
// Provisional (unread fec4a3555900, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Pteramander
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{7}{U}")))
        .costs_less_by(&Amount::Count(&cards_in(
            Zone::Graveyard,
            &Players::You,
            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        )))
        .effect(&Effect::Adapt(4))])
    .card();
