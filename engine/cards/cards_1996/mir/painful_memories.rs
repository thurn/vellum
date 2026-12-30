// Generated from the card store by `just card header`: notes go below the end marker.
//! Painful Memories {1}{B}
//! Sorcery
//!
//! Look at target opponent's hand and choose a card from it. Put that card on top of that player's
//! library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PainfulMemories
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            look_at(you(), hand_of(&target_player())),
            choose(
                you(),
                cards_in(Zone::Hand, &target_player(), Filter::Any),
                Prompt::new(Purpose::Choose).most(1),
            ),
            put_into_library(those(), LibraryPosition::Top),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And, Join::Stop]).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Card)),
    ])])
    .card();
