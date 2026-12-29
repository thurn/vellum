// Generated from the card store by `just card header`: notes go below the end marker.
//! Anya, Merciless Angel {3}{R}{W}
//! Legendary Creature — Angel, 4/4
//!
//! Flying
//! Anya gets +3/+3 for each opponent whose life total is less than half their starting life total.
//! As long as an opponent's life total is less than half their starting life total, Anya has
//! indestructible.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::phrases::{AN_OPPONENT_IS_BELOW_HALF_LIFE, OPPONENTS_BELOW_HALF_LIFE};

const THREE_FOR_EACH: Amount = Amount::Times(3, &OPPONENTS_BELOW_HALF_LIFE);

pub static CARD: CardDef = Printed::AnyaMercilessAngel
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &THREE_FOR_EACH,
                &THREE_FOR_EACH,
                PtSigns::Plus,
            )],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(AN_OPPONENT_IS_BELOW_HALF_LIFE),
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
    ])
    .card();
