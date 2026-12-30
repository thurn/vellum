// Generated from the card store by `just card header`: notes go below the end marker.
//! Codsworth, Handy Helper {2}{W}
//! Legendary Artifact Creature — Robot, 2/3
//!
//! Commanders you control have ward {2}.
//! {T}: Add {W}{W}. Spend this mana only to cast Aura and/or Equipment spells.
//! {T}: Attach target Aura or Equipment you control to target creature you control. Activate only
//! as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_AURA_OR_EQUIPMENT: Filter = Filter::AnyOf(&[
    Filter::All(&[Filter::Subtype(Subtype::Aura), Filter::Whose(&Players::You)]),
    Filter::All(&[
        Filter::Subtype(Subtype::Equipment),
        Filter::Whose(&Players::You),
    ]),
]);

pub static CARD: CardDef = Printed::CodsworthHandyHelper
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Commander,
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::tap_for_mana(ManaSet::of(ManaColor::White, 2)).spent_only(&ManaRestriction {
            cast: Filter::AnyOf(&[
                Filter::Subtype(Subtype::Aura),
                Filter::Subtype(Subtype::Equipment),
            ]),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
        Ability::activated(Cost::TAP)
            .as_a_sorcery()
            .targeting(&[
                TargetSpec::one(TargetKind::Permanent, YOUR_AURA_OR_EQUIPMENT),
                TargetSpec::one(TargetKind::Permanent, creature_you_control()),
            ])
            .effect(&attach(target(), nth_target(1))),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{2}")))])
    .card();
