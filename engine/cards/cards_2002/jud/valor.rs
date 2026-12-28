// Generated from the card store by `just card header`: notes go below the end marker.
//! Valor {3}{W}
//! Creature — Incarnation, 2/2
//!
//! First strike
//! As long as this card is in your graveyard and you control a Plains, creatures you control have
//! first strike.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Valor
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(creature_you_control()),
        condition: Some(Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Plains),
                Filter::Whose(&Players::You),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
    })
    .in_graveyard()])
    .card();
