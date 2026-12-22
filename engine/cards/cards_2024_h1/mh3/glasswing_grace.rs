// Generated from the card store by `just card header`: notes go below the end marker.
//! Glasswing Grace {3}{W/B}{W/B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2 and has flying and lifelink.
//!
//! Age-Graced Chapel
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W} or {B}.
// End of the generated card header.
// Phase draft 5fb99dbda206: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::GlasswingGrace,
    PrintedShape::GlasswingGrace,
    &[
        Printed::GlasswingGrace.abilities(&[
            Ability::spell().target(&TargetSpec::creature()),
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::FLYING.union(Keywords::LIFELINK)),
                ],
            }),
        ]),
        Printed::AgeGracedChapel.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet {
                colors: 0b00_0101,
                amount: 1,
            }),
        ]),
    ],
);
