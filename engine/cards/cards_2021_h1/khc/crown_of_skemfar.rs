// Generated from the card store by `just card header`: notes go below the end marker.
//! Crown of Skemfar {2}{G}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 for each Elf you control and has reach.
//! {2}{G}: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread cb9483b9df2f, rulings, ui): `just set debt` says what is left to settle.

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
