// Generated from the card store by `just card header`: notes go below the end marker.
//! Blessed Respite {1}{G}
//! Instant
//!
//! Target player shuffles their graveyard into their library. Prevent all combat damage that would
//! be dealt this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlessedRespite
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            shuffle_into(
                target_player(),
                cards_in(Zone::Graveyard, &target_player(), Filter::Any),
            ),
            prevent_damage(
                Recipients::Both(
                    Players::EachPlayer,
                    Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::Any,
                    },
                ),
                Prevention::All,
                None,
                PreventSide::To,
                true,
            ),
        ]))])
    .card();
