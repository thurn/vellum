// Generated from the card store by `just card header`: notes go below the end marker.
//! Fists of the Demigod {1}{B/R}
//! Enchantment — Aura
//!
//! Enchant creature
//! As long as enchanted creature is black, it gets +1/+1 and has wither. (It deals damage to
//! creatures in the form of -1/-1 counters.)
//! As long as enchanted creature is red, it gets +1/+1 and has first strike.
// End of the generated card header.
// Provisional (unread d0dc0894756e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FistsOfTheDemigod
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Colors(Colors::BLACK),
            )),
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::WITHER),
            ],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Colors(Colors::RED),
            )),
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
        }),
    ])
    .card();
