// Generated from the card store by `just card header`: notes go below the end marker.
//! Solstice Revelations {2}{R}
//! Instant — Lesson
//!
//! Exile cards from the top of your library until you exile a nonland card. You may cast that card
//! without paying its mana cost if the spell's mana value is less than the number of Mountains you
//! control. If you don't cast that card this way, put it into your hand.
//! Flashback {6}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const MOUNTAINS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Mountain),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::SolsticeRevelations
    .abilities(&[Ability::spell().effect(&Effect::ExileUntil {
        player: Players::You,
        matching: ExileMatch::Card {
            filter: nonland(),
            below: None,
        },
        when_found: &for_each_object(
            those(),
            &sequence(&[
                Effect::MayCast {
                    player: Players::You,
                    card: Objects::Each,
                    terms: &CastTerms::FREE,
                    free_below: Some(MOUNTAINS),
                    copy: false,
                    face: CastFace::Up,
                    within_x: false,
                    any_number: false,
                    instead: None,
                },
                if_then(
                    Condition::Not(&Condition::Did),
                    &return_to_hand(Objects::Each),
                ),
            ]),
        ),
    })])
    .casting(&[CastingOption::Flashback {
        cost: mana("{6}{R}"),
        parts: &[],
    }])
    .card();
