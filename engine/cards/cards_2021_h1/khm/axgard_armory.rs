// Generated from the card store by `just card header`: notes go below the end marker.
//! Axgard Armory
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W}.
//! {1}{R}{R}{W}, {T}, Sacrifice this land: Search your library for an Aura card and/or an Equipment
//! card, reveal them, put them into your hand, then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AxgardArmory
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::activated(Cost::of(
            mana("{1}{R}{R}{W}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&Effect::Search {
            player: you(),
            filter: Filter::AnyOf(&[
                Filter::Subtype(Subtype::Aura),
                Filter::Subtype(Subtype::Equipment),
            ]),
            count: Amount::Fixed(2),
            found: Found::RevealOneOfEachToHand,
        }),
    ])
    .card();
