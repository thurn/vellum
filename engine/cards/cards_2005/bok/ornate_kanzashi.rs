// Generated from the card store by `just card header`: notes go below the end marker.
//! Ornate Kanzashi {5}
//! Artifact
//!
//! {2}, {T}: Target opponent exiles the top card of their library. You may play that card this
//! turn.
// End of the generated card header.
// Provisional (unread 4fae096b7a9f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrnateKanzashi
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                exile(top_of_library(&target_player(), 1)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played().worded_this_turn(),
                ),
            ]))],
    )
    .card();
