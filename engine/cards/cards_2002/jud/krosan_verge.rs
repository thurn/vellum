// Generated from the card store by `just card header`: notes go below the end marker.
//! Krosan Verge
//! Land
//!
//! This land enters tapped.
//! {T}: Add {C}.
//! {2}, {T}, Sacrifice this land: Search your library for a Forest card and a Plains card, put them
//! onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrosanVerge
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &Effect::Search {
                player: you(),
                filter: Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Forest),
                    Filter::Subtype(Subtype::Plains),
                ]),
                count: Amount::Fixed(2),
                found: Found::OneOfEach(PutTo::Battlefield { tapped: true }),
            },
        ),
    ])
    .card();
