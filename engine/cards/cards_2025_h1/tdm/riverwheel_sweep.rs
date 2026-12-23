// Generated from the card store by `just card header`: notes go below the end marker.
//! Riverwheel Sweep {2/U}{2/R}{2/W}
//! Sorcery
//!
//! Tap target creature. Put three stun counters on it. (If a permanent with a stun counter would
//! become untapped, remove one from it instead.)
//! Exile the top two cards of your library. Choose one of them. Until the end of your next turn,
//! you may play that card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiverwheelSweep
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Tap(target()),
            add_counters(target(), CounterKind::Stun, 3),
            exile(top_of_library(&you(), 2)),
            choose(you(), those(), Prompt::new(Purpose::Choose).most(1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ]))])
    .card();
