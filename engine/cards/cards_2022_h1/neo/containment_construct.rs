// Generated from the card store by `just card header`: notes go below the end marker.
//! Containment Construct {2}
//! Artifact Creature — Construct, 2/1
//!
//! Whenever you discard a card, you may exile that card from your graveyard. If you do, you may
//! play that card this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A discarded card that went elsewhere, as one with madness does, is not in the graveyard to
/// exile.
static EXILE_IT: Effect = exile(Objects::TriggeredOnIn(Zone::Graveyard));

pub static CARD: CardDef = Printed::ContainmentConstruct
    .abilities(&[
        Ability::triggered(&Trigger::discards(Players::You)).effect(&sequence(&[
            may(you(), &EXILE_IT),
            if_then(
                Condition::Did,
                &permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played().worded_this_turn(),
                ),
            ),
        ])),
    ])
    .card();
