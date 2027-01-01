// Generated from the card store by `just card header`: notes go below the end marker.
//! Seize the Day {3}{R}
//! Sorcery
//!
//! Untap target creature. After this main phase, there is an additional combat phase followed by an
//! additional main phase.
//! Flashback {2}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeizeTheDay
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Untap(target()),
            Effect::Turn(TurnEffect::AdditionalPhases {
                after: TurnPhase::Main,
                phases: &[TurnPhase::Combat, TurnPhase::Main],
                only: None,
            }),
        ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{2}{R}"),
        parts: &[],
    }])
    .card();
