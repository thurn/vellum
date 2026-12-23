// Generated from the card store by `just card header`: notes go below the end marker.
//! Mjölnir's Might {3}{R}
//! Sorcery
//!
//! Mjölnir's Might deals 4 damage to target player.
//! Exile the top card of your library. Until the end of your next turn, you may play that card.
// End of the generated card header.
// Phase draft 5fb8e574e0f6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MjolnirsMight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            deal_damage_to(target_player(), 4),
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ]))])
    .card();
