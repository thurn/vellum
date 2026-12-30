// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcane Endeavor {5}{U}{U}
//! Sorcery
//!
//! Roll two d8 and choose one result. Draw cards equal to that result. Then you may cast an instant
//! or sorcery spell with mana value less than or equal to the other result from your hand without
//! paying its mana cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Read of the face that would be cast, not of the card (see CR 601.3e).
static TERMS: CastTerms = CastTerms::FREE.spells(&instant_or_sorcery());

static DRAW_THEN_CAST: Effect = Effect::assign_pair(
    &Effect::Draw {
        player: you(),
        count: Amount::ThatMany,
    },
    &Effect::MayCast {
        player: you(),
        card: cards_in(Zone::Hand, &you(), Filter::Any),
        terms: &TERMS,
        free_below: Some(Amount::Plus(1, &Amount::ThatMany)),
        copy: false,
        face: CastFace::Up,
        within_x: false,
        any_number: false,
        instead: None,
    },
);

pub static CARD: CardDef = Printed::ArcaneEndeavor
    .abilities(&[
        Ability::spell().effect(&Effect::Choice(ChoiceEffect::RollGroup(GroupRoll {
            players: you(),
            count: Amount::Fixed(2),
            sides: 8,
            bonus: Amount::Fixed(0),
            highest_only: false,
            then: &[DRAW_THEN_CAST],
        }))),
    ])
    .card();
