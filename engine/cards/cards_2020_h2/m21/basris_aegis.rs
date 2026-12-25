// Generated from the card store by `just card header`: notes go below the end marker.
//! Basri's Aegis {2}{W}{W}
//! Sorcery
//!
//! Put a +1/+1 counter on each of up to two target creatures. You may search your library and/or
//! graveyard for a card named Basri, Devoted Paladin, reveal it, and put it into your hand. If you
//! search your library this way, shuffle.
// End of the generated card header.
// Provisional (unread b3ae6f009439, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BasrisAegis
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::Stop, vellum_card::Join::And])
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            may(
                you(),
                &Effect::SearchZones {
                    searcher: Players::You,
                    owner: &Players::You,
                    zones: &[Zone::Library, Zone::Graveyard],
                    filter: Filter::Named("Basri, Devoted Paladin"),
                    count: Amount::Fixed(1),
                    found: Found::RevealToHand,
                    either: true,
                },
            ),
        ]))])
    .card();
