// Generated from the card store by `just card header`: notes go below the end marker.
//! Order of Sacred Dusk {6}{W}{B}
//! Creature — Vampire Knight, 5/5
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Flying, lifelink, haste
//! Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of
//! turn.)
//! Other Vampires you control have exalted.
// End of the generated card header.
// Provisional (unread dd13a3a88bc2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrderOfSacredDusk
    .keywords(
        Keywords::CONVOKE
            .union(Keywords::FLYING)
            .union(Keywords::HASTE)
            .union(Keywords::LIFELINK),
    )
    .abilities(&[
        Ability::exalted(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Vampire),
            ]))),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::exalted()])
    .card();
