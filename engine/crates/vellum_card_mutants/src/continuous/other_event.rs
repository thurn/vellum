//! The event a replacement effect's mutant replaces.

use vellum_card::{Draws, Replaced};

/// The event that differs from `replaces` in which draws, entries or discards it leaves alone.
pub(super) fn other_event(replaces: Replaced) -> Option<Replaced> {
    match replaces {
        Replaced::Draw(player, draws) => Some(Replaced::Draw(
            player,
            match draws {
                // For the first extra draw, every later one is replaced too.
                Draws::Each | Draws::FirstExceptDrawStepFirst => Draws::ExceptFirstInDrawStep,
                // The first of a draw step is left alone, and the first extra one is replaced.
                Draws::FirstEachTurn => Draws::FirstExceptDrawStepFirst,
                Draws::ExceptFirstInDrawStep
                | Draws::FirstInDrawStep
                | Draws::Nth(_)
                | Draws::FirstTo(_)
                | Draws::FromCyclingOtherNonland => Draws::Each,
            },
        )),
        Replaced::Enters { objects, not_cast } => Some(Replaced::Enters {
            objects,
            not_cast: !not_cast,
        }),
        Replaced::EntersNotCastFromHand(objects) | Replaced::EntersPlayed(objects) => {
            Some(Replaced::Enters {
                objects,
                not_cast: false,
            })
        }
        // Cycling a card is replaced too.
        Replaced::PutIntoNotCycled(objects, zone) => Some(Replaced::PutInto(objects, zone)),
        _ => None,
    }
}
