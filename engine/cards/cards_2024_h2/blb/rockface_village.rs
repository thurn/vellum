// Generated from the card store by `just card header`: notes go below the end marker.
//! Rockface Village
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add {R}. Spend this mana only to cast a creature spell.
//! {R}, {T}: Target Lizard, Mouse, Otter, or Raccoon you control gets +1/+0 and gains haste until
//! end of turn. Activate only as a sorcery.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CREATURE_SPELLS: ManaRestriction = ManaRestriction {
    cast: creature(),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::RockfaceVillage
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)).spent_only(&CREATURE_SPELLS),
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Lizard),
                    Filter::Subtype(Subtype::Mouse),
                    Filter::Subtype(Subtype::Otter),
                    Filter::Subtype(Subtype::Raccoon),
                ]),
                yours(),
            ])))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::HASTE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
