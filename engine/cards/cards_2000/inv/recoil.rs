// Generated from the card store by `just card header`: notes go below the end marker.
//! Recoil {1}{U}{B}
//! Instant
//!
//! Return target permanent to its owner's hand. Then that player discards a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Recoil
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Any))
        .effect(&sequence(&[
            return_to_hand(target()),
            discard(Players::OwnerOf(target()), 1),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RECOIL: &str = Card::Recoil;
    const SOLDIER: &str = "Soldier Token";

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Recoil of a token still makes its owner discard")
                .interaction(&[Card::RaiseTheAlarm])
                .library(P1, &[Card::RaiseTheAlarm])
                .hand(P0, &[RECOIL])
                .battlefield(P0, &[Card::Island, Card::Island, Card::Swamp])
                .permanents(P1, &[Permanent::token(SOLDIER)])
                .hand(P1, &[Card::Forest])
                .actions(&[
                    ME.casts(RECOIL),
                    ME.targets(SOLDIER),
                    Resolve,
                    THEM.controls(SOLDIER, 0),
                    THEM.has(Zone::Graveyard, Card::Forest, 1),
                ]),
        ];
}
