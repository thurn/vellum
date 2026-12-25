// Generated from the card store by `just card header`: notes go below the end marker.
//! Glaive of the Guildpact {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+0 for each Gate you control and has vigilance and menace. (A creature
//! with menace can't be blocked except by two or more creatures.)
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread bf5c93522cc2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlaiveOfTheGuildpact
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::pt_by(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Gate),
                        Filter::Whose(&Players::You),
                    ]))),
                    &Amount::Fixed(0),
                    PtSigns::Plus,
                ),
                Modification::AddKeywords(Keywords::VIGILANCE),
                Modification::AddKeywords(Keywords::MENACE),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
