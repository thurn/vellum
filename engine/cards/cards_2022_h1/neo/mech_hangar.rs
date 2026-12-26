// Generated from the card store by `just card header`: notes go below the end marker.
//! Mech Hangar
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add one mana of any color. Spend this mana only to cast a Pilot or Vehicle spell.
//! {3}, {T}: Target Vehicle becomes an artifact creature until end of turn.
// End of the generated card header.
// Provisional (unread c5ce49ab1700, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MechHangar
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&ManaRestriction {
            cast: Filter::AnyOf(&[
                Filter::Subtype(Subtype::Pilot),
                Filter::Subtype(Subtype::Vehicle),
            ]),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Vehicle),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddTypes(
                    Types::ARTIFACT.union(Types::CREATURE),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();
