// Generated from the card store by `just card header`: notes go below the end marker.
//! Lurking Informant {1}{U/B}
//! Creature — Human Rogue, 1/2
//!
//! ({U/B} can be paid with either {U} or {B}.)
//! {2}, {T}: Look at the top card of target player's library. You may put that card into that
//! player's graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LurkingInformant
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                look_at(you(), top_of_library(&target_player(), 1)),
                may(
                    you(),
                    &put_into_graveyard(top_of_library(&target_player(), 1)),
                ),
            ]))],
    )
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
