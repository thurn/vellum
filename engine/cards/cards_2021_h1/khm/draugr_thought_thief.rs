// Generated from the card store by `just card header`: notes go below the end marker.
//! Draugr Thought-Thief {2}{U}
//! Creature — Zombie Rogue, 3/2
//!
//! When this creature enters, look at the top card of target player's library. You may put that
//! card into their graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DraugrThoughtThief
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            look_at(you(), top_of_library(&target_player(), 1)),
            may(
                you(),
                &put_into_graveyard(top_of_library(&target_player(), 1)),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
