// Generated from the card store by `just card header`: notes go below the end marker.
//! March of Reckless Joy {X}{R}
//! Instant
//!
//! As an additional cost to cast this spell, you may exile any number of red cards from your hand.
//! This spell costs {2} less to cast for each card exiled this way.
//! Exile the top X cards of your library. You may play up to two of those cards until the end of
//! your next turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarchOfRecklessJoy
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(top_of_library_amount(&Players::You, &Amount::X)),
        permit_cast(
            you(),
            those(),
            Duration::EndOfYourNextTurn,
            CastTerms::PLAIN.played().up_to(2),
        ),
    ]))])
    .casting(&[CastingOption::ReducingExileFromHand {
        filter: Filter::Colors(Colors::RED),
        less: 2,
    }])
    .card();
