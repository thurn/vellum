// Generated from the card store by `just card header`: notes go below the end marker.
//! Tek {5}
//! Artifact Creature — Dragon, 2/2
//!
//! This creature gets +0/+2 as long as you control a Plains, has flying as long as you control an
//! Island, gets +2/+0 as long as you control a Swamp, has first strike as long as you control a
//! Mountain, and has trample as long as you control a Forest.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Tek
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(exists(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Plains),
                yours(),
            ])))),
            modifications: &[Modification::ModifyPt(0, 2)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(exists(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Island),
                yours(),
            ])))),
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(exists(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Swamp),
                yours(),
            ])))),
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(exists(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Mountain),
                yours(),
            ])))),
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(exists(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Forest),
                yours(),
            ])))),
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
    ])
    .card();
