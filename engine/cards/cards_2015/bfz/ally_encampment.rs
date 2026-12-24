// Generated from the card store by `just card header`: notes go below the end marker.
//! Ally Encampment
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add one mana of any color. Spend this mana only to cast an Ally spell.
//! {1}, {T}, Sacrifice this land: Return target Ally you control to its owner's hand.
// End of the generated card header.
// Provisional (unread 18d47eb06c9f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AllyEncampment
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&ManaRestriction {
            cast: Filter::Subtype(Subtype::Ally),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Subtype(Subtype::Ally), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
