// Generated from the card store by `just card header`: notes go below the end marker.
//! Trap the Trespassers {2}{U}
//! Instant
//!
//! Secret council — Each player secretly votes for a creature you don't control, then those votes
//! are revealed. For each creature with one or more votes, put that many stun counters on it, then
//! tap it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_YOU_DONT_CONTROL: Filter =
    Filter::All(&[creature(), Filter::Not(&Filter::Whose(&Players::You))]);

pub static CARD: CardDef = Printed::TrapTheTrespassers
    .abilities(
        &[Ability::spell().effect(&Effect::secret_vote_for_creatures(
            CREATURE_YOU_DONT_CONTROL,
            &Effect::ForEachObject {
                objects: those(),
                effect: &sequence(&[
                    Effect::AddCounters {
                        objects: Objects::Each,
                        kind: CounterKind::Stun,
                        count: Amount::VotesReceived,
                    },
                    Effect::Tap(Objects::Each),
                ]),
            },
        ))],
    )
    .card();
