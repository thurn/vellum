// Generated from the card store by `just card header`: notes go below the end marker.
//! Mjölnir's Might {3}{R}
//! Sorcery
//!
//! Mjölnir's Might deals 4 damage to target player.
//! Exile the top card of your library. Until the end of your next turn, you may play that card.
// End of the generated card header.
// Provisional (unread 5fb8e574e0f6, rulings, ui): `just set debt` says what is left to settle.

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
