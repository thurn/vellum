// Generated from the card store by `just card header`: notes go below the end marker.
//! Mantle of the Ancients {3}{W}{W}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! When this Aura enters, return any number of target Aura and/or Equipment cards from your
//! graveyard to the battlefield attached to enchanted creature.
//! Enchanted creature gets +1/+1 for each Aura and Equipment attached to it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const AURA_OR_EQUIPMENT: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Aura),
    Filter::Subtype(Subtype::Equipment),
]);

/// "Each Aura and Equipment attached to it", this Aura included.
const ATTACHED: Amount = Amount::Count(&permanents(Filter::All(&[
    AURA_OR_EQUIPMENT,
    Filter::AttachedTo(&Objects::AttachedTo),
])));

// An Aura that can't enchant the creature stays in the graveyard. An Equipment that can't equip it
// enters unattached (CR 301.5e), though a ruling of 2021-07-23 says of both that they stay.
pub static CARD: CardDef = Printed::MantleOfTheAncients
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(creature_you_control())),
        when_enters(&put_onto_attached(
            &onto_battlefield(target()),
            &Filter::OneOf(&Objects::AttachedTo),
        ))
        .target(&TargetSpec::up_to(
            u8::MAX,
            TargetKind::GraveyardCard,
            Filter::All(&[AURA_OR_EQUIPMENT, yours()]),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(&ATTACHED, &ATTACHED, PtSigns::Plus)],
        }),
    ])
    .card();
