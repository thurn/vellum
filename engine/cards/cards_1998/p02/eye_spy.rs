// Generated from the card store by `just card header`: notes go below the end marker.
//! Eye Spy {U}
//! Sorcery
//!
//! Look at the top card of target player's library. You may put that card into their graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EyeSpy
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            look_at(you(), top_of_library(&target_player(), 1)),
            may(
                you(),
                &put_into_graveyard(top_of_library(&target_player(), 1)),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
