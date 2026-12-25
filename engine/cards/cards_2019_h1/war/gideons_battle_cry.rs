// Generated from the card store by `just card header`: notes go below the end marker.
//! Gideon's Battle Cry {2}{W}{W}
//! Sorcery
//!
//! Put a +1/+1 counter on each creature you control. You may search your library and/or graveyard
//! for a card named Gideon, the Oathsworn, reveal it, and put it into your hand. If you search your
//! library this way, shuffle.
// End of the generated card header.
// Provisional (unread 5254d584a833, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GideonsBattleCry
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::Stop, vellum_card::Join::And])
        .effect(&sequence(&[
            add_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                CounterKind::PlusOne,
                1,
            ),
            may(
                you(),
                &Effect::SearchZones {
                    searcher: Players::You,
                    owner: &Players::You,
                    zones: &[Zone::Library, Zone::Graveyard],
                    filter: Filter::Named("Gideon, the Oathsworn"),
                    count: Amount::Fixed(1),
                    found: Found::RevealToHand,
                    either: true,
                },
            ),
        ]))])
    .card();
