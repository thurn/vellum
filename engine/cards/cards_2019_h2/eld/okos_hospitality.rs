// Generated from the card store by `just card header`: notes go below the end marker.
//! Oko's Hospitality {3}{G}{U}
//! Instant
//!
//! Creatures you control have base power and toughness 3/3 until end of turn. You may search your
//! library and/or graveyard for a card named Oko, the Trickster, reveal it, and put it into your
//! hand. If you search your library this way, shuffle.
// End of the generated card header.
// Provisional (unread d2aee26581cf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OkosHospitality
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::SetBasePt(
                &Amount::Fixed(3),
                &Amount::Fixed(3),
            )],
            Duration::EndOfTurn,
        ),
        may(
            you(),
            &Effect::SearchZones {
                searcher: Players::You,
                owner: &Players::You,
                zones: &[Zone::Library, Zone::Graveyard],
                filter: Filter::Named("Oko, the Trickster"),
                count: Amount::Fixed(1),
                found: Found::RevealToHand,
                either: true,
            },
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::And])])
    .card();
