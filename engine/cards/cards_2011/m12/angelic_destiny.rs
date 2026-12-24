// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Destiny {2}{W}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +4/+4, has flying and first strike, and is an Angel in addition to its
//! other types.
//! When enchanted creature dies, return this card to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelicDestiny
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(4, 4),
                Modification::AddSubtype(Subtype::Angel),
                Modification::AddKeywords(Keywords::FLYING.union(Keywords::FIRST_STRIKE)),
            ],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&return_to_hand(this_card_in_graveyard())),
    ])
    .card();
