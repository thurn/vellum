// Generated from the card store by `just card header`: notes go below the end marker.
//! Aang's Journey {2}
//! Sorcery — Lesson
//!
//! Kicker {2} (You may pay an additional {2} as you cast this spell.)
//! Search your library for a basic land card. If this spell was kicked, instead search your library
//! for a basic land card and a Shrine card. Reveal those cards, put them into your hand, then
//! shuffle.
//! You gain 2 life.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC: Filter = Filter::All(&[land(), Filter::Supertypes(Supertypes::BASIC)]);

pub static CARD: CardDef = Printed::AangsJourney
    .abilities(&[Ability::spell().effect(&sequence(&[
        if_else(
            Condition::Paid(CastingKind::Kicker),
            &Effect::Search {
                player: you(),
                filter: Filter::AnyOf(&[BASIC, Filter::Subtype(Subtype::Shrine)]),
                count: Amount::Fixed(2),
                found: Found::RevealOneOfEachToHand,
            },
            &search(you(), BASIC, Found::RevealToHand),
        ),
        gain_life(you(), 2),
    ]))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
