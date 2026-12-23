// Generated from the card store by `just card header`: notes go below the end marker.
//! Crown of Skemfar {2}{G}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 for each Elf you control and has reach.
//! {2}{G}: Return this card from your graveyard to your hand.
// End of the generated card header.
// Phase draft cb9483b9df2f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrownOfSkemfar
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::pt_by(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Elf),
                        Filter::Whose(&Players::You),
                    ]))),
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Elf),
                        Filter::Whose(&Players::You),
                    ]))),
                    PtSigns::Plus,
                ),
                Modification::AddKeywords(Keywords::REACH),
            ],
        }),
        Ability::activated(Cost::mana(mana("{2}{G}")))
            .in_graveyard()
            .effect(&return_to_hand(this())),
    ])
    .card();
