// Generated from the card store by `just card header`: notes go below the end marker.
//! Red Scarab {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't be blocked by red creatures.
//! Enchanted creature gets +2/+2 as long as an opponent controls a red permanent.
// End of the generated card header.
// Provisional (unread 33fb5792e289, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RedScarab
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&blocked_by(
            Objects::AttachedTo,
            BlockedBy::Matching(&Filter::Colors(Colors::RED)),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Whose(&Players::EachOpponent),
                        Filter::Colors(Colors::RED),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
    ])
    .card();
