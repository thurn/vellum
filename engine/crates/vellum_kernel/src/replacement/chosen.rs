//! What a permanent chooses as it enters, for the check of its replacement effects.
//!
//! Implements: none. Checks whether the engine supports a replacement effect definition.

use vellum_card::{Ability, ChosenKind, Filter, Rewrite};

use crate::subtypes::CREATURE_TYPES;

/// How many permanents already on the battlefield the face chooses as it enters.
pub(super) fn permanents_chosen(face: &vellum_card::Face) -> usize {
    (face.abilities.iter())
        .filter_map(Ability::replacement)
        .filter(|r| {
            matches!(
                r.rewrite,
                Rewrite::ChoosePermanent { .. }
                    | Rewrite::PutCounterOnControlled { .. }
                    | Rewrite::ExchangeRulesTextWithChosen(_)
            )
        })
        .count()
}

/// Whether a permanent can choose a value of `kind` as it enters among those `among` accepts:
/// a card name, a card type by a filter of card types alone, a color other than printed ones, or a
/// creature type by a list of creature types.
pub(super) fn chooses_among(kind: ChosenKind, among: &Filter) -> bool {
    match kind {
        ChosenKind::CardName => true,
        ChosenKind::CardType => {
            matches!(*among, Filter::Types(_) | Filter::Not(&Filter::Types(_)))
        }
        ChosenKind::Color => matches!(
            *among,
            Filter::Not(&Filter::ColorWords(_)) | Filter::ColorWords(_)
        ),
        ChosenKind::BasicLandType => {
            let Filter::AnyOf(types) = *among else {
                return false;
            };
            !types.is_empty()
                && types.iter().all(|word| {
                    matches!(word, Filter::SubtypeWord(word)
                        if crate::chosen::BASIC_LAND_TYPES.contains(&word.printed().name()))
                })
        }
        ChosenKind::CreatureType => {
            let Filter::AnyOf(types) = *among else {
                return false;
            };
            !types.is_empty()
                && types.iter().all(|word| {
                    matches!(word, Filter::SubtypeWord(word)
                        if word.printed().card_type().intersects(CREATURE_TYPES))
                })
        }
        ChosenKind::TwoColors
        | ChosenKind::ColorAndCreatureType
        | ChosenKind::PlaneswalkerType
        | ChosenKind::Word
        | ChosenKind::Direction
        | ChosenKind::Parity
        | ChosenKind::ColorOrColorless
        | ChosenKind::ArtifactOrColor
        | ChosenKind::Anchor
        | ChosenKind::WordOfEach
        | ChosenKind::Keywords
        | ChosenKind::Player
        | ChosenKind::Opponent
        | ChosenKind::TwoPlayers
        | ChosenKind::NonbasicLandType
        | ChosenKind::LandType
        | ChosenKind::SecondBasicLandType
        | ChosenKind::Number { .. } => false,
    }
}
