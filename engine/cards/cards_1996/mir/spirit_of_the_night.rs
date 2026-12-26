// Generated from the card store by `just card header`: notes go below the end marker.
//! Spirit of the Night {6}{B}{B}{B}
//! Legendary Creature — Demon Spirit, 6/5
//!
//! Flying, trample, haste, protection from black
//! Spirit of the Night has first strike as long as it's attacking.
// End of the generated card header.
// Provisional (unread b9b2eb1bb2b6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiritOfTheNight
    .keywords(
        Keywords::FLYING
            .union(Keywords::HASTE)
            .union(Keywords::TRAMPLE),
    )
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLACK,
            ))],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Is(this(), Filter::Attacking)),
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
