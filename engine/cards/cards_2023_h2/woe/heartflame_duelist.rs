// Generated from the card store by `just card header`: notes go below the end marker.
//! Heartflame Duelist {1}{W}
//! Creature — Human Knight, 3/1
//!
//! Instant and sorcery spells you control have lifelink.
//!
//! Heartflame Slash {2}{R}
//! Instant — Adventure
//!
//! Heartflame Slash deals 3 damage to any target. (Then exile this card. You may cast the creature
//! later from exile.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::HeartflameDuelist,
    PrintedShape::HeartflameDuelist,
    &[
        Printed::HeartflameDuelist.abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[
                Filter::InZone(Zone::Stack),
                yours(),
                Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
        })]),
        Printed::HeartflameSlash.abilities(&[Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3))]),
    ],
);
