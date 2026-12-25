// Generated from the card store by `just card header`: notes go below the end marker.
//! White Scarab {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't be blocked by white creatures.
//! Enchanted creature gets +2/+2 as long as an opponent controls a white permanent.
// End of the generated card header.
// Provisional (unread 53c00fdb1c8e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhiteScarab
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&blocked_by(
            Objects::AttachedTo,
            BlockedBy::Matching(&Filter::Colors(Colors::WHITE)),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Whose(&Players::EachOpponent),
                        Filter::Colors(Colors::WHITE),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
    ])
    .card();
