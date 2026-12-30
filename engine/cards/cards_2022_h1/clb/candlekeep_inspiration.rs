// Generated from the card store by `just card header`: notes go below the end marker.
//! Candlekeep Inspiration {4}{U}
//! Sorcery
//!
//! Until end of turn, creatures you control have base power and toughness X/X, where X is the
//! number of cards you own in exile and in your graveyard that are instant cards, are sorcery
//! cards, and/or have an Adventure.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const INSTANT_SORCERY_OR_ADVENTURE: Filter =
    Filter::AnyOf(&[instant_or_sorcery(), Filter::HasAdventure]);

const OWNED_CARDS: Objects = Objects::And(
    &Objects::All {
        zone: Zone::Exile,
        filter: Filter::All(&[Filter::Owned(&Players::You), INSTANT_SORCERY_OR_ADVENTURE]),
    },
    &cards_in(Zone::Graveyard, &Players::You, INSTANT_SORCERY_OR_ADVENTURE),
);

const X: Amount = Amount::Count(&OWNED_CARDS);

pub static CARD: CardDef = Printed::CandlekeepInspiration
    .abilities(&[Ability::spell().effect(&modify(
        permanents(creature_you_control()),
        &[Modification::SetBasePt(&X, &X)],
        Duration::EndOfTurn,
    ))])
    .card();
