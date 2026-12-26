// Generated from the card store by `just card header`: notes go below the end marker.
//! Hazoret's Undying Fury {4}{R}{R}
//! Sorcery
//!
//! Shuffle your library, then exile the top four cards. You may cast any number of spells with mana
//! value 5 or less from among them without paying their mana costs. Lands you control don't untap
//! during your next untap step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HazoretsUndyingFury
    .abilities(&[Ability::spell().effect(&sequence(&[
        shuffle(you()),
        exile(top_of_library(&Players::You, 4)),
        may_cast_any_number_free(you(), those(), Amount::Plus(1, &Amount::Fixed(5))),
        Effect::Keyword(&KeywordEffect::NextTime(NextTime::KeepTapped(
            you(),
            Types::LAND,
        ))),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
