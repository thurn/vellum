// Generated from the card store by `just card header`: notes go below the end marker.
//! Giada, Font of Hope {1}{W}
//! Legendary Creature — Angel, 2/2
//!
//! Flying, vigilance
//! Each other Angel you control enters with an additional +1/+1 counter on it for each Angel you
//! already control.
//! {T}: Add {W}. Spend this mana only to cast an Angel spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ANGELS: Filter = Filter::All(&[Filter::Subtype(Subtype::Angel), yours()]);

pub static CARD: CardDef = Printed::GiadaFontOfHope
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::replacing(&Replacement::others_enter_with_counters(
            &ANGELS,
            CounterKind::PlusOne,
            &Amount::Count(&permanents(ANGELS)),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)).spent_only(&ManaRestriction {
            cast: Filter::Subtype(Subtype::Angel),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
    ])
    .card();
