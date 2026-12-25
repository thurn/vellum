// Generated from the card store by `just card header`: notes go below the end marker.
//! Dissection Tools {5}
//! Artifact — Equipment
//!
//! When this Equipment enters, manifest dread, then attach this Equipment to that creature.
//! Equipped creature gets +2/+2 and has deathtouch and lifelink.
//! Equip—Sacrifice a creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DissectionTools
    .abilities(&[
        when_enters(&sequence(&[manifest_dread(you()), attach(this(), those())])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::DEATHTOUCH.union(Keywords::LIFELINK)),
            ],
        }),
        Ability::equip_for(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
