// Generated from the card store by `just card header`: notes go below the end marker.
//! Spy Network {U}
//! Instant
//!
//! Look at target player's hand, the top card of that player's library, and any face-down creatures
//! they control. Look at the top four cards of your library, then put them back in any order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpyNetwork
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            look_at(you(), hand_of(&target_player())),
            look_at(you(), top_of_library(&target_player(), 1)),
            look_at(
                you(),
                permanents_controlled_by(
                    &target_player(),
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::FaceDown]),
                ),
            ),
            reorder_top(you(), 4),
        ]))])
    .card();
