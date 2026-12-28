// Generated from the card store by `just card header`: notes go below the end marker.
//! Graceful Reprieve {1}{W}
//! Instant
//!
//! When target creature dies this turn, return that card to the battlefield under its owner's
//! control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GracefulReprieve
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&delay_with(1, target())),
        Ability::triggered(&Trigger::carried_dies_this_turn())
            .effect(&return_to_battlefield(that_card())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::GracefulReprieve;
    const BEARS: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("the target dies this turn and its card returns under its owner's control")
        .interaction(&[Card::Murder])
        .battlefield(
            P0,
            &[
                Card::Plains,
                Card::Plains,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
            ],
        )
        .hand(P0, &[SELF, Card::Murder])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(SELF),
            Resolve,
            ME.casts(Card::Murder),
            Resolve,
            THEM.controls(BEARS, 0),
            THEM.has(Zone::Graveyard, BEARS, 1),
            Resolve,
            THEM.controls(BEARS, 1),
            THEM.has(Zone::Graveyard, BEARS, 0),
        ])];
}
