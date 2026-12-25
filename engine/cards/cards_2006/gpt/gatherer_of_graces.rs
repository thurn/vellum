// Generated from the card store by `just card header`: notes go below the end marker.
//! Gatherer of Graces {1}{G}
//! Creature — Human Druid, 1/2
//!
//! This creature gets +1/+1 for each Aura attached to it.
//! Sacrifice an Aura: Regenerate this creature.
// End of the generated card header.
// Provisional (unread f3167d66aede, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GathererOfGraces
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Aura),
                    Filter::AttachedTo(&Objects::This),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Aura),
                    Filter::AttachedTo(&Objects::This),
                ]))),
                PtSigns::Plus,
            )],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Aura,
        ))]))
        .effect(&regenerate(this())),
    ])
    .card();
