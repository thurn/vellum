// Generated from the card store by `just card header`: notes go below the end marker.
//! Tournament Grounds
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add {R}, {W}, or {B}. Spend this mana only to cast a Knight or Equipment spell.
// End of the generated card header.
// Provisional (unread e85a8cf5583f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TournamentGrounds
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1101,
            amount: 1,
        })
        .spent_only(&ManaRestriction {
            cast: Filter::AnyOf(&[
                Filter::Subtype(Subtype::Knight),
                Filter::Subtype(Subtype::Equipment),
            ]),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
    ])
    .card();
