// Generated from the card store by `just card header`: notes go below the end marker.
//! Press the Enemy {2}{U}{U}
//! Instant
//!
//! Return target spell or nonland permanent an opponent controls to its owner's hand. You may cast
//! an instant or sorcery spell with equal or lesser mana value from your hand without paying its
//! mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPELL_KIND: Filter = Filter::AnyOf(&[
    Filter::Types(Types::INSTANT),
    Filter::Types(Types::SORCERY),
]);

pub static CARD: CardDef = Printed::PressTheEnemy
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::SpellOrPermanent,
            // A spell is never a land, so one filter covers "spell or nonland permanent".
            Filter::All(&[
                Filter::Whose(&Players::EachOpponent),
                Filter::Not(&Filter::Types(Types::LAND)),
            ]),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            Effect::MayCast {
                player: you(),
                card: cards_in(Zone::Hand, &you(), Filter::Any),
                terms: &CastTerms::FREE.spells(&SPELL_KIND),
                free_below: Some(Amount::Plus(1, &Amount::ManaValue(target()))),
                copy: false,
                face: CastFace::Up,
                within_x: false,
                any_number: false,
                instead: None,
            },
        ]))])
    .card();
